mod actions;
mod assets;
mod browser;
mod dev;
mod hotkeys;
mod nav;
mod settings;
mod sidebar;
mod statusbar;
mod tasks;
mod topbar;
mod ui;
mod util;

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use gpui::Role::TreeGrid;
use gpui::div;
use gpui::prelude::*;
use notify::Watcher;
use traccia::error;
use traccia::info;

use crate::assets::Assets;
use crate::assets::Icon;
use crate::browser::Browser;
use crate::sidebar::Sidebar;
use crate::statusbar::Statusbar;
use crate::topbar::Topbar;

struct BrowserPane {
    browser: gpui::Entity<Browser>,
    _focus_subscription: gpui::Subscription,
    _change_subscription: gpui::Subscription,
}

struct FM {
    focus_handle: gpui::FocusHandle,
    panes: Vec<BrowserPane>,
    active_browser: gpui::Entity<Browser>,
    places: gpui::Entity<Vec<(PathBuf, Icon)>>,
    devices: gpui::Entity<dev::Devices>,
    templates: gpui::Entity<HashSet<PathBuf>>,
    templates_watcher: Option<notify::RecommendedWatcher>,

    _device_task: gpui::Task<()>,
    _templates_watch_task: Option<gpui::Task<()>>,
}

impl FM {
    fn new_browser_pane(win: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> BrowserPane {
        let browser = cx.new(Browser::new);
        let focus = browser.read(cx).focus_handle().clone();
        let pane = browser.clone();
        let focus_subscription = cx.on_focus_in(&focus, win, move |this, _, cx| {
            if this.active_browser != pane {
                this.active_browser = pane.clone();
                cx.notify();
            }
        });

        let change_subscription = cx.observe(&browser, |this, changed, cx| {
            if this.active_browser == changed {
                cx.notify();
            }
        });

        BrowserPane {
            browser,
            _focus_subscription: focus_subscription,
            _change_subscription: change_subscription,
        }
    }
}

impl Render for FM {
    fn render(
        &mut self,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();

        div()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .flex()
            .flex_col()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_new_tab))
            .on_action(cx.listener(Self::on_new_window))
            .on_action(cx.listener(Self::on_new_folder))
            .on_action(cx.listener(Self::on_new_file))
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
            .on_action(cx.listener(Self::on_show_hidden))
            .on_action(cx.listener(Self::on_show_thumbnails))
            .on_action(cx.listener(Self::on_split_pane))
            .on_action(cx.listener(Self::on_close_pane))
            .on_action(cx.listener(Self::on_set_view_mode))
            .on_action(cx.listener(Self::on_set_sort_by))
            .on_action(cx.listener(Self::on_set_sort_order))
            .on_action(cx.listener(Self::on_set_folders_first))
            .on_action(cx.listener(Self::on_set_hidden_first))
            .on_action(cx.listener(Self::on_set_case_sensitive))
            .on_action(cx.listener(Self::on_set_color_mode))
            .on_action(cx.listener(Self::on_go))
            .child(Topbar::new(
                &self.focus_handle,
                &self.active_browser,
                &self.places,
                &self.devices,
                &self.templates,
            ))
            .child(ui::Separator::new())
            .child(
                self.panes.iter().enumerate().fold(
                    div()
                        .w_full()
                        .min_h_0()
                        .flex()
                        .flex_row()
                        .flex_1()
                        .child(Sidebar::new(
                            &self.active_browser,
                            &self.places,
                            &self.devices,
                        ))
                        .child(ui::Separator::new().vertical()),
                    |row, (i, pane)| {
                        let row = if i > 0 {
                            row.child(ui::Separator::new().vertical())
                        } else {
                            row
                        };

                        row.child(pane.browser.clone())
                    },
                ),
            )
            .child(ui::Separator::new())
            .child(Statusbar::new(gpui::Entity::clone(&self.active_browser)))
    }
}

fn main() {
    _ = traccia::init(
        traccia::Config::default()
            .with_min_level(traccia::debug_or_info!())
            .with_module_filter("zbus", traccia::LevelFilter::Warn)
            .with_module_filter("tracing", traccia::LevelFilter::Warn),
    );

    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut gpui::App| {
            ui::init(cx);
            info!("ui initialized");

            info!("setings initialized");
            settings::init(cx);

            hotkeys::init(cx);
            info!("hotkeys initialized");

            cx.open_window(gpui::WindowOptions::default(), |window, cx| {
                cx.new(|cx| {
                    let pane = FM::new_browser_pane(window, cx);
                    let active_browser = pane.browser.clone();
                    let focus_handle = active_browser.read(cx).focus_handle().clone();

                    focus_handle.focus(window, cx);

                    let mut templates_watcher = None;
                    let mut templates_task = None;

                    if let Some(templates) = dirs::template_dir() {
                        let (tx, rx) = async_channel::bounded(1);

                        match notify::recommended_watcher(
                            move |res: notify::Result<notify::Event>| match res {
                                Ok(ev)
                                    if matches!(
                                        ev.kind,
                                        notify::EventKind::Create(_)
                                            | notify::EventKind::Modify(_)
                                            | notify::EventKind::Remove(_)
                                    ) =>
                                {
                                    for path in &ev.paths {
                                        let _ = tx.try_send((path.clone(), ev.kind));
                                    }
                                }
                                Ok(_) => {}
                                Err(e) => error!("failed to watch directory: {}", e),
                            },
                        ) {
                            Ok(mut w) => {
                                if let Err(e) =
                                    w.watch(&templates, notify::RecursiveMode::NonRecursive)
                                {
                                    error!("failed to watch templates directory: {}", e);
                                } else {
                                    info!("watching templates directory");
                                    templates_watcher = Some(w);
                                    templates_task = FM::watch_templates(cx, rx);
                                }
                            }
                            Err(e) => error!("failed to watch templates directory: {}", e),
                        }
                    }

                    FM {
                        focus_handle: cx.focus_handle(),
                        panes: vec![pane],
                        active_browser,
                        places: cx.new(|_| {
                            [
                                (dirs::home_dir(), Icon::new("house")),
                                (dirs::desktop_dir(), Icon::new("dock")),
                                (dirs::document_dir(), Icon::new("book-open")),
                                (dirs::download_dir(), Icon::new("download")),
                                (dirs::audio_dir(), Icon::new("music")),
                                (dirs::picture_dir(), Icon::new("book-image")),
                                (dirs::public_dir(), Icon::new("users")),
                                (dirs::template_dir(), Icon::new("book-dashed")),
                                (dirs::video_dir(), Icon::new("video")),
                            ]
                            .into_iter()
                            .filter_map(|(path, icon)| path.map(|p| (p, icon)))
                            .collect()
                        }),
                        devices: cx.new(|_| dev::Devices::default()),
                        templates: cx.new(|_| {
                            let mut templates = HashSet::new();
                            let Some(templates_dir) = dirs::template_dir() else {
                                return templates;
                            };

                            let Ok(rd) = fs::read_dir(&templates_dir) else {
                                return templates;
                            };

                            for entry in rd.flatten() {
                                templates.insert(entry.path());
                            }

                            templates
                        }),
                        templates_watcher,
                        _device_task: FM::watch_devices(cx),
                        _templates_watch_task: templates_task,
                    }
                })
            })
            .detach_and_log_err(cx);

            cx.activate(true);
            info!("window activated");
        });
}
