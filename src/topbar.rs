use gpui::Styled;
use gpui::div;

use crate::ui;

#[derive(gpui::IntoElement)]
pub struct Topbar;

impl Topbar {
    pub fn new() -> Self {
        Self
    }
}

impl gpui::RenderOnce for Topbar {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();

        div().w_full().h(ui::TOPBAR_HEIGHT).bg(theme.surface)
    }
}
