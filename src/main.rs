mod actions;
mod assets;
mod bottombar;
mod drag;
mod files;
mod headers;
mod hotkeys;
mod nav;
mod navbar;
mod settings;
mod sidebar;
mod theme;
mod thumbnail;
mod topbar;
mod ui;
mod util;

use gpui_kit as gpui;

use futures_util::StreamExt;
use gpui::base::input::InputEvent;
use gpui::base::input::InputState;
use gpui::component::Theme;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use jwalk::rayon;
use notify::Watcher;
use std::collections::HashMap;
use std::collections::HashSet;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use traccia::error;
use traccia::info;
use udisks2::zbus;

use crate::actions::SearchScope;
use crate::assets::Assets;
use crate::settings::Settings;

struct FM {
    // App components
    focus: gpui::FocusHandle,
    files_scroll: gpui::UniformListScrollHandle,

    // State
    settings: Settings,
    current: PathBuf,
    entries: Vec<nav::Entry>,
    selected: HashSet<PathBuf>,
    places: Vec<(PathBuf, &'static str)>,
    address: gpui::Entity<InputState>,
    search_scope: Option<SearchScope>,
    search: gpui::Entity<InputState>,
    search_results: Vec<nav::Entry>,
    searching: bool,
    devices: Vec<nav::Device>,
    active_menu: Option<topbar::ActiveMenu>,

    watcher: Option<notify::RecommendedWatcher>,

    // cache
    thumbs: HashMap<PathBuf, Arc<gpui::Image>>,

    // Tasks
    _search_task: Option<gpui::Task<()>>,
    _devices_task: gpui::Task<()>,
    _watcher_task: Option<gpui::Task<()>>,
    _thumb_task: Option<gpui::Task<()>>,
}

impl FM {
    pub fn new(window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> io::Result<Self> {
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
            (dirs::data_dir().map(|p| p.join("Trash/files")), "trash.svg"),
        ]
        .into_iter()
        .filter_map(|(path, icon)| path.map(|path| (path, icon)))
        .collect::<Vec<_>>();

        let address = cx.new(|cx| InputState::new(window, cx).placeholder("Path"));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));

        let mut this = Self {
            focus: cx.focus_handle(),
            files_scroll: gpui::UniformListScrollHandle::new(),
            settings: Settings::default(),
            current: path.clone(),
            entries: Vec::new(),
            selected: HashSet::new(),
            places,
            address,
            search_scope: None,
            search,
            search_results: Vec::new(),
            searching: false,
            devices: Vec::new(),
            active_menu: None,
            watcher: None,
            thumbs: HashMap::new(),
            _search_task: None,
            _devices_task: Self::watch_devices(cx),
            _watcher_task: None,
            _thumb_task: None,
        };

        this.navigate(&path, window, cx)?;
        this.fetch_devices(cx);

        cx.subscribe_in(&this.address, window, |this, input, ev, win, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                let path = PathBuf::from(input.read(cx).value().as_str());

                if let Err(e) = this.navigate(path, win, cx) {
                    error!("{}", e);
                } else {
                    win.blur(cx);
                }
            }
        })
        .detach();

        cx.subscribe_in(&this.search, window, |this, input, ev, win, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) && this.searching {
                this.stop_search(win, cx);
                return;
            }

            if !matches!(ev, InputEvent::Change) {
                return;
            }

            let query = input.read(cx).value().to_string();

            match this.search_scope {
                Some(SearchScope::Global) => {
                    this.search_global(query, cx);
                }
                Some(SearchScope::Local) => {
                    cx.notify();
                }
                None => {}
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
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> io::Result<()>
    where
        P: AsRef<Path>,
    {
        let should_watch = self.current.as_path() != path.as_ref() || self.watcher.is_none();
        let dir_changed = self.current.as_path() != path.as_ref();

        self.entries = nav::list_dir(&path, &self.settings)?;
        self.current = path.as_ref().to_path_buf();
        self.selected.clear();
        if dir_changed {
            self.thumbs.clear();
        }
        self.load_thumbnails(cx);
        self.stop_search(win, cx);

        self.address.update(cx, |state, cx| {
            state.set_value(self.current.to_string_lossy().into_owned(), win, cx);
        });

        if should_watch && let Err(err) = self.watch_folder(win, cx) {
            error!("Failed to watch folder: {err}");
        }

        cx.notify();

        Ok(())
    }

    fn fetch_devices(&mut self, cx: &mut gpui::Context<Self>) {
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

    fn watch_devices(cx: &mut gpui::Context<Self>) -> gpui::Task<()> {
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
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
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

    fn watch_folder(
        &mut self,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> notify::Result<()> {
        let (tx, rx) = async_channel::bounded(1);

        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
                Ok(event) if !event.kind.is_access() => {
                    let _ = tx.try_send(());
                }
                Err(e) => error!("watcher error: {}", e),
                _ => {}
            })?;

        watcher.watch(&self.current, notify::RecursiveMode::NonRecursive)?;

        self.watcher = Some(watcher);
        self._watcher_task = Some(cx.spawn_in(win, async move |this, cx| {
            while rx.recv().await.is_ok() {
                if this
                    .update_in(cx, |_, win, cx| {
                        win.dispatch_action(Box::new(actions::Refresh), cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));

        info!("watching folder: {}", self.current.display());

        Ok(())
    }

    fn stop_search(&mut self, win: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        self.search_scope = None;

        self.search.update(cx, |state, cx| {
            state.set_value("", win, cx);
        });

        self.search_results.clear();
        self.searching = false;
    }

    fn search_global(&mut self, query: String, cx: &mut gpui::Context<Self>) {
        self._search_task = None;
        self.search_results.clear();
        self.searching = !query.is_empty();

        cx.notify();

        if !self.searching {
            return;
        }

        let root = self.current.clone();
        let show_hidden = self.settings.show_hidden;
        let task = cx
            .background_executor()
            .spawn(async move { nav::search_dir(&root, &query, show_hidden) });

        self._search_task = Some(cx.spawn(async move |this, cx| {
            let paths = task.await;

            let _ = this.update(cx, |this, cx| {
                this.search_results = paths
                    .into_iter()
                    .filter_map(|p| nav::Entry::from_path(p).ok())
                    .collect();

                this.searching = false;
                cx.notify();
            });
        }))
    }

    fn load_thumbnails(&mut self, cx: &mut gpui::Context<Self>) {
        self._thumb_task = None;

        let todo: Vec<PathBuf> = self
            .entries
            .iter()
            .filter(|e| thumbnail::is_supported(e))
            .map(|e| e.path().to_path_buf())
            .filter(|p| !self.thumbs.contains_key(p))
            .collect();

        if todo.is_empty() {
            return;
        }

        let (tx, rx) = async_channel::unbounded::<(PathBuf, Vec<u8>)>();

        rayon::spawn(move || {
            use rayon::prelude::*;
            todo.par_iter()
                .for_each_init(fast_image_resize::Resizer::new, |resizer, p| {
                    if tx.is_closed() {
                        return; // user navigated away
                    }
                    if let Ok(bytes) = thumbnail::generate(p, resizer) {
                        let _ = tx.send_blocking((p.clone(), bytes));
                    }
                });
        });

        self._thumb_task = Some(cx.spawn(async move |this, cx| {
            while let Ok((path, bytes)) = rx.recv().await {
                let image = Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Jpeg, bytes));
                if this
                    .update(cx, |this, cx| {
                        this.thumbs.insert(path, image);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }
}

impl gpui::Render for FM {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let theme = Theme::global(cx);
        let indices = self.visible_indices(cx);
        let item_count = indices.len();

        div()
            .size_full()
            .track_focus(&self.focus)
            .bg(theme.background)
            .text_color(theme.foreground)
            .flex()
            .flex_col()
            .overflow_hidden()
            .key_context(hotkeys::CONTEXT)
            .on_action(cx.listener(Self::on_new_tab))
            .on_action(cx.listener(Self::on_new_window))
            .on_action(cx.listener(Self::on_new_folder))
            .on_action(cx.listener(Self::on_new_empty_file))
            .on_action(cx.listener(Self::on_new_from_template))
            .on_action(cx.listener(Self::on_open))
            .on_action(cx.listener(Self::on_open_terminal))
            .on_action(cx.listener(Self::on_close_tab))
            .on_action(cx.listener(Self::on_close_window))
            .on_action(cx.listener(Self::on_close_all_windows))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_rename))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_invert_selection))
            .on_action(cx.listener(Self::on_unselect_all))
            .on_action(cx.listener(Self::on_trash))
            .on_action(cx.listener(Self::on_delete))
            .on_action(cx.listener(Self::on_refresh))
            .on_action(cx.listener(Self::on_toggle_hidden_files))
            .on_action(cx.listener(Self::on_toggle_thumbnails))
            .on_action(cx.listener(Self::on_toggle_checkboxes))
            .on_action(cx.listener(Self::on_set_sorting_by))
            .on_action(cx.listener(Self::on_set_sorting_order))
            .on_action(cx.listener(Self::on_toggle_folders_first))
            .on_action(cx.listener(Self::on_toggle_hidden_first))
            .on_action(cx.listener(Self::on_toggle_case_sensitive))
            .on_action(cx.listener(Self::on_set_view))
            .on_action(cx.listener(Self::on_go))
            .on_action(cx.listener(Self::on_go_up))
            .on_action(cx.listener(Self::on_toggle_search))
            .child(self.topbar(cx))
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
                            .child(self.headers())
                            .child(ui::h_separator())
                            .child(self.files(indices, cx)),
                    ),
            )
            .child(ui::h_separator())
            .child(self.bottombar(item_count))
    }
}

fn main() {
    _ = traccia::init(
        traccia::Config::default()
            .with_min_level(traccia::debug_or_info!())
            .with_module_filter("zbus", traccia::LevelFilter::Warn)
            .with_module_filter("tracing", traccia::LevelFilter::Warn),
    );

    gpui::application()
        .with_assets(Assets)
        .run(|cx: &mut gpui::App| {
            gpui::init(cx);
            hotkeys::init(cx);

            cx.set_text_rendering_mode(gpui::TextRenderingMode::Subpixel);

            let bounds = gpui::Bounds::centered(None, gpui::size(px(1280.), px(720.)), cx);

            gpui::open_window(
                gpui::WindowOptions {
                    window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    theme::apply(window.appearance().into(), cx);
                    cx.new(|cx| FM::new(window, cx).unwrap())
                },
            )
            .unwrap();

            cx.activate(true);
        });
}
