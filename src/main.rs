mod ui;

use gpui::div;
use gpui::prelude::*;

struct FM {}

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
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(ui::Button::new("1").label("plain").plain())
                    .child(ui::Button::new("2").label("Primary").primary())
                    .child(ui::Button::new("3").label("Secondary").secondary())
                    .child(ui::Button::new("4").label("Danger").danger()),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut gpui::App| {
        ui::init(cx);
        cx.open_window(gpui::WindowOptions::default(), |_, cx| cx.new(|_| FM {}))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
}
