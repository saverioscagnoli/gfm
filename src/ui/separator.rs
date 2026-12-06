use gpui::Styled;
use gpui::div;
use gpui::px;

use crate::ui::Theme;

#[derive(gpui::IntoElement)]
pub struct Separator(gpui::Div);

impl Separator {
    pub fn new() -> Self {
        Self(div().w_full().h(px(1.)))
    }

    pub fn vertical(mut self) -> Self {
        self.0 = self.0.w(px(1.)).h_full();
        self
    }
}

impl gpui::RenderOnce for Separator {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let t = cx.global::<Theme>();

        self.0.bg(t.border)
    }
}
