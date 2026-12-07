mod actions;
mod assets;
mod browser;
mod hotkeys;
mod nav;
mod settings;
mod sidebar;
mod statusbar;
mod topbar;
mod ui;

use gpui::div;
use gpui::prelude::*;
use traccia::info;

use crate::assets::Assets;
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

    pub fn add_browser(&mut self, win: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        let pane = Self::new_browser_pane(win, cx);

        self.active_browser = gpui::Entity::clone(&pane.browser);
        self.panes.push(pane);

        let focus_handle = self.active_browser.read(cx).focus_handle().clone();
        focus_handle.focus(win, cx);

        cx.notify();
    }

    fn close_browser(
        &mut self,
        index: usize,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if self.panes.len() <= 1 || index >= self.panes.len() {
            return;
        }

        let closed = self.panes.remove(index);

        if closed.browser == self.active_browser {
            let next_index = index.min(self.panes.len() - 1);
            self.active_browser = gpui::Entity::clone(&self.panes[next_index].browser);

            let focus_handle = self.active_browser.read(cx).focus_handle().clone();
            focus_handle.focus(win, cx);
        }

        cx.notify();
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
            .on_action(cx.listener(Self::on_split_pane))
            .on_action(cx.listener(Self::on_toggle_show_hidden))
            .on_action(cx.listener(Self::on_set_theme))
            .on_action(cx.listener(Self::on_toggle_theme))
            .child(Topbar::new())
            .child(ui::Separator::new())
            .child(
                div()
                    .w_full()
                    .min_h_0()
                    .flex()
                    .flex_1()
                    .child(Sidebar::new())
                    .child(ui::Separator::new().vertical())
                    .children(
                        self.panes
                            .iter()
                            .map(|pane| gpui::Entity::clone(&pane.browser)),
                    ),
            )
            .child(ui::Separator::new())
            .child(Statusbar::new(self.active_browser.read(cx).status_text()))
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

                    FM {
                        focus_handle: cx.focus_handle(),
                        panes: vec![pane],
                        active_browser,
                    }
                })
            })
            .detach_and_log_err(cx);

            cx.activate(true);
            info!("window activated");
        });
}
