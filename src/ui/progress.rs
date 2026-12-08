use gpui::ParentElement;
use gpui::Styled;
use gpui::div;
use gpui::px;
use gpui::relative;

use crate::ui::Theme;

#[derive(gpui::IntoElement)]
pub struct ProgressBar {
    fraction: f32,
}

impl ProgressBar {
    pub fn new(fraction: f32) -> Self {
        Self {
            fraction: if fraction.is_finite() {
                fraction.clamp(0.0, 1.0)
            } else {
                0.0
            },
        }
    }
}

impl gpui::RenderOnce for ProgressBar {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<Theme>();

        div()
            .w_full()
            .h(px(6.0))
            .rounded_sm()
            .overflow_hidden()
            .bg(theme.surface_hover)
            .child(
                div()
                    .h_full()
                    .w(relative(self.fraction))
                    .rounded_sm()
                    .bg(theme.primary),
            )
    }
}
