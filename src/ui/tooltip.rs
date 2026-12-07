use gpui::ParentElement;
use gpui::Styled;
use gpui::div;

use crate::ui;

pub struct Tooltip(pub &'static str);

impl gpui::Render for Tooltip {
    fn render(
        &mut self,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();

        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(theme.surface_hover)
            .text_color(theme.foreground)
            .text_sm()
            .child(self.0)
    }
}
