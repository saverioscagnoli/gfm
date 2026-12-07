use gpui::ParentElement;
use gpui::Styled;
use gpui::div;

use crate::ui;

#[derive(gpui::IntoElement)]
pub struct Statusbar {
    text: String,
}

impl Statusbar {
    pub fn new(text: String) -> Self {
        Self { text }
    }
}

impl gpui::RenderOnce for Statusbar {
    fn render(self, _win: &mut gpui::Window, _cx: &mut gpui::App) -> impl gpui::IntoElement {
        div()
            .w_full()
            .h(ui::STATUSBAR_HEIGHT)
            .flex()
            .items_center()
            .px_6()
            .text_xs()
            .child(self.text)
    }
}
