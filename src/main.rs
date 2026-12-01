mod assets;
mod bottombar;
mod files;
mod nav;
mod navbar;
mod sidebar;
mod topbar;
mod ui;
mod util;

use futures_util::StreamExt;
use gpui_kit::{div, prelude::*, px, rgb};
use std::{
    io,
    path::{Path, PathBuf},
};
use traccia::error;
use udisks2::zbus;

use crate::assets::Assets;

struct FM {
    current: PathBuf,
    entries: Vec<nav::Entry>,
    places: Vec<(PathBuf, &'static str)>,
    devices: Vec<nav::Device>,
    devices_task: gpui_kit::Task<()>,
}

impl FM {
    fn new(cx: &mut gpui_kit::Context<Self>) -> io::Result<Self> {
        let path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let places = [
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

        let mut this = Self {
            entries: Vec::new(),
            current: path.clone(),
            places,
            devices: Vec::new(),
            devices_task: Self::watch_devices(cx),
        };

        this.navigate(&path, cx)?;
        this.fetch_devices(cx);

        Ok(this)
    }

    fn navigate<P>(&mut self, path: P, cx: &mut gpui_kit::Context<Self>) -> io::Result<()>
    where
        P: AsRef<Path>,
    {
        self.entries = nav::list_dir(&path)?;
        self.current = path.as_ref().to_path_buf();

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

    fn open_device(&mut self, device: nav::Device, cx: &mut gpui_kit::Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = async {
                let client = udisks2::Client::new().await?;
                device.mount(&client).await
            }
            .await;

            match result {
                Ok(path) => {
                    let _ = this.update(cx, |this, cx| {
                        if let Err(e) = this.navigate(&path, cx) {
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
        div()
            .size_full()
            .bg(rgb(0x181818))
            .text_color(rgb(0xffffff))
            .flex()
            .flex_col()
            .child(self.topbar())
            .child(ui::h_separator())
            .child(self.navbar(cx))
            .child(ui::h_separator())
            .child(
                div()
                    .w_full()
                    .h_full()
                    .flex()
                    .child(self.sidebar(cx))
                    .child(ui::v_separator())
                    .child(self.files(cx)),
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
            let bounds = gpui_kit::Bounds::centered(None, gpui_kit::size(px(1280.), px(720.)), cx);

            cx.open_window(
                gpui_kit::WindowOptions {
                    window_bounds: Some(gpui_kit::WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|cx| FM::new(cx).unwrap()),
            )
            .unwrap();

            cx.activate(true);
        });
}
