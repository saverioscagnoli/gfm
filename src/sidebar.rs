use gpui::Styled;
use gpui::div;

use crate::ui;

#[derive(gpui::IntoElement)]
pub struct Sidebar;

impl Sidebar {
    pub fn new() -> Self {
        Self
    }
}

impl gpui::RenderOnce for Sidebar {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();

        div().w(ui::SIDEBAR_WIDTH).h_full().bg(theme.surface)
    }
}
