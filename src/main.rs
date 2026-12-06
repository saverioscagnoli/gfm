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

struct FM {
    focus_handle: gpui::FocusHandle,
    browser: gpui::Entity<Browser>,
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
                    .child(gpui::Entity::clone(&self.browser)),
            )
            .child(ui::Separator::new())
            .child(Statusbar::new())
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

            cx.open_window(gpui::WindowOptions::default(), |_, cx| {
                cx.new(|cx| FM {
                    focus_handle: cx.focus_handle(),
                    browser: cx.new(|cx| Browser::new(cx)),
                })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
            info!("window activated");
        });
}
