mod actions;
mod assets;
mod bottombar;
mod files;
mod hotkeys;
mod nav;
mod navbar;
mod settings;
mod sidebar;
mod theme;
mod topbar;
mod ui;
mod util;

use futures_util::StreamExt;
use gpui_kit::base::StyledExt;
use gpui_kit::base::input::InputEvent;
use gpui_kit::base::input::InputState;
use gpui_kit::component::Theme;
use gpui_kit::div;
use gpui_kit::prelude::*;
use gpui_kit::px;
use gpui_kit::rgb;
use std::collections::HashSet;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use traccia::error;
use udisks2::zbus;

use crate::assets::Assets;
use crate::settings::Settings;

struct FM {
    // App components
    focus: gpui_kit::FocusHandle,
    files_scroll: gpui_kit::UniformListScrollHandle,

    // State
    settings: Settings,
    current: PathBuf,
    entries: Vec<nav::Entry>,
    selected: HashSet<PathBuf>,
    places: Vec<(PathBuf, &'static str)>,
    address: gpui_kit::Entity<InputState>,
    devices: Vec<nav::Device>,

    // Tasks
    _devices_task: gpui_kit::Task<()>,
}

impl FM {
    fn new(window: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<Self>) -> io::Result<Self> {
        let path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let places = [
            (dirs::home_dir(), "home.svg"),
            (dirs::desktop_dir(), "desktop.svg"),
            (dirs::document_dir(), "documents.svg"),
            (dirs::download_dir(), "downloads.svg"),
            (dirs::audio_dir(), "music.svg"),
            (dirs::picture_dir(), "pictures.svg"),
            (dirs::public_dir(), "public.svg"),
            (dirs::template_dir(), "templates.svg"),
            (dirs::video_dir(), "videos.svg"),
        ]
        .into_iter()
        .filter_map(|(path, icon)| path.map(|path| (path, icon)))
        .collect::<Vec<_>>();

        let address = cx.new(|cx| InputState::new(window, cx).placeholder("path"));

        let mut this = Self {
            focus: cx.focus_handle(),
            files_scroll: gpui_kit::UniformListScrollHandle::new(),
            settings: Settings::default(),
            current: path.clone(),
            entries: Vec::new(),
            selected: HashSet::new(),
            places,
            address,
            devices: Vec::new(),
            _devices_task: Self::watch_devices(cx),
        };

        this.navigate(&path, window, cx)?;
        this.fetch_devices(cx);

        cx.subscribe_in(&this.address, window, |this, input, event, win, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                let path = PathBuf::from(input.read(cx).value().as_str());

                if let Err(e) = this.navigate(path, win, cx) {
                    error!("{}", e);
                } else {
                    win.blur(cx);
                }
            }
        })
        .detach();

        cx.observe_window_appearance(window, |_, window, cx| {
            theme::apply(window.appearance().into(), cx);
            cx.notify();
        })
        .detach();

        Ok(this)
    }

    fn navigate<P>(
        &mut self,
        path: P,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> io::Result<()>
    where
        P: AsRef<Path>,
    {
        self.entries = nav::list_dir(&path)?;
        self.current = path.as_ref().to_path_buf();
        self.selected.clear();

        self.address.update(cx, |state, cx| {
            state.set_value(self.current.to_string_lossy().into_owned(), window, cx);
        });

        cx.notify();

        Ok(())
    }

    fn fetch_devices(&mut self, cx: &mut gpui_kit::Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = async {
                let client = udisks2::Client::new().await?;
                nav::list_devices(&client).await
            }
            .await;

            match result {
                Ok(devices) => {
                    let _ = this.update(cx, |this, cx| {
                        this.devices = devices;
                        cx.notify();
                    });
                }
                Err(e) => error!("{}", e),
            }
        })
        .detach();
    }

    fn watch_devices(cx: &mut gpui_kit::Context<Self>) -> gpui_kit::Task<()> {
        cx.spawn(async move |this, cx| {
            let result = async {
                let connection = zbus::Connection::system().await?;
                let client = udisks2::Client::new_for_connection(connection.clone()).await?;
                let mut stream = nav::watch_devices(&connection).await?;
                let devices = nav::list_devices(&client).await?;

                if this
                    .update(cx, |this, cx| {
                        this.devices = devices;
                        cx.notify();
                    })
                    .is_err()
                {
                    return Ok::<(), udisks2::Error>(());
                }

                while let Some(message) = stream.next().await {
                    let message = message?;
                    let header = message.header();
                    let changed = header.member().is_some_and(|member| {
                        matches!(
                            member.as_str(),
                            "InterfacesAdded" | "InterfacesRemoved" | "PropertiesChanged"
                        )
                    });

                    if !changed {
                        continue;
                    }

                    match nav::list_devices(&client).await {
                        Ok(devices) => {
                            if this
                                .update(cx, |this, cx| {
                                    this.devices = devices;
                                    cx.notify();
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                        Err(e) => error!("{}", e),
                    }
                }

                Ok(())
            }
            .await;

            if let Err(e) = result {
                error!("{}", e);
            }
        })
    }

    fn open_device(
        &mut self,
        device: nav::Device,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        cx.spawn_in(window, async move |this, cx| {
            let result = async {
                let client = udisks2::Client::new().await?;
                device.mount(&client).await
            }
            .await;

            match result {
                Ok(path) => {
                    let _ = this.update_in(cx, |this, window, cx| {
                        if let Err(e) = this.navigate(&path, window, cx) {
                            error!("{}", e);
                        }
                    });
                }
                Err(e) => error!("{}", e),
            }
        })
        .detach();
    }
}

impl gpui_kit::Render for FM {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl IntoElement {
        let theme = Theme::global(cx);

        div()
            .size_full()
            .track_focus(&self.focus)
            .bg(theme.background)
            .text_color(theme.foreground)
            .flex()
            .flex_col()
            .overflow_hidden()
            .key_context(hotkeys::CONTEXT)
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_toggle_hidden_files))
            .on_action(cx.listener(Self::on_quit))
            .child(self.topbar())
            .child(ui::h_separator())
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .flex()
                    .child(self.sidebar(cx))
                    .child(ui::v_separator())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(self.navbar(cx))
                            .child(ui::h_separator())
                            .child(self.files(cx)),
                    ),
            )
            .child(ui::h_separator())
            .child(self.bottombar())
    }
}

fn main() {
    _ = traccia::init(traccia::Config::default().with_min_level(traccia::debug_or_info!()));

    gpui_kit::application()
        .with_assets(Assets)
        .run(|cx: &mut gpui_kit::App| {
            gpui_kit::component::init(cx);
            hotkeys::init(cx);

            cx.set_text_rendering_mode(gpui_kit::TextRenderingMode::Subpixel);

            Theme::update(cx, |theme| {
                theme.background = rgb(0x181818).into();
                theme.foreground = rgb(0xe8e8e8).into();

                theme.sidebar = rgb(0x1c1c1c).into();
                theme.sidebar_foreground = rgb(0xe8e8e8).into();

                theme.primary = rgb(0x505050).into();
                theme.primary_foreground = rgb(0xffffff).into();

                theme.muted = rgb(0x303030).into();
                theme.muted_foreground = rgb(0x909090).into();

                theme.accent = rgb(0x252525).into();
                theme.accent_foreground = rgb(0xe8e8e8).into();

                theme.border = rgb(0x333333).into();
                theme.input = rgb(0x404040).into();
                theme.ring = rgb(0x606060).into();
                theme.caret = rgb(0xffffff).into();

                theme.focus_ring = false;

                theme.progress_bar = rgb(0xffffff).into();
                theme.popover = rgb(0x252525).into();
                theme.popover_foreground = rgb(0xe8e8e8).into();

                // Menu buttons
                theme.secondary = rgb(0x252525).into();
                theme.secondary_foreground = rgb(0xe8e8e8).into();
                theme.secondary_hover = rgb(0x303030).into();
                theme.secondary_active = rgb(0x363636).into();

                // Hovered menu items
                theme.accent = rgb(0x363636).into();
                theme.accent_foreground = rgb(0xffffff).into();
            });

            let bounds = gpui_kit::Bounds::centered(None, gpui_kit::size(px(1280.), px(720.)), cx);

            cx.open_window(
                gpui_kit::WindowOptions {
                    window_bounds: Some(gpui_kit::WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |window, cx| {
                    theme::apply(window.appearance().into(), cx);
                    cx.new(|cx| FM::new(window, cx).unwrap())
                },
            )
            .unwrap();

            cx.activate(true);
        });
}
