use gpui_kit as gpui;

use gpui::div;
use gpui::prelude::*;
use gpui::rgb;

pub struct FileDragPreview {
    pub count: usize,
}

impl gpui::Render for FileDragPreview {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded_md()
            .bg(rgb(0x363636))
            .child(format!("{} items", self.count))
    }
}
