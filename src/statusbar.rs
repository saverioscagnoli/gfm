use gpui::ParentElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;

use crate::browser::Browser;
use crate::ui;

#[derive(gpui::IntoElement)]
pub struct Statusbar {
    browser: gpui::Entity<Browser>,
}

impl Statusbar {
    pub fn new(browser: gpui::Entity<Browser>) -> Self {
        Self { browser }
    }
}

impl gpui::RenderOnce for Statusbar {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();
        let browser = self.browser.read(cx);
        let items = browser.visible().len();
        let selected = browser.selected().len();

        div()
            .w_full()
            .h(ui::STATUSBAR_HEIGHT)
            .flex()
            .items_center()
            .gap_4()
            .px_6()
            .text_xs()
            .bg(theme.surface)
            .child(format!("{} items", items))
            .when(selected > 0, |div| {
                div.child(format!("{} selected", selected))
            })
    }
}
