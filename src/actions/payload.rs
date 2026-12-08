use std::path::PathBuf;

use crate::FM;
use crate::settings::ColorMode;
use crate::settings::Settings;
use crate::settings::SortBy;
use crate::settings::SortOrder;
use crate::settings::ViewMode;
use crate::ui;

#[derive(gpui::Action)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SetViewMode(pub ViewMode);

#[derive(gpui::Action)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SetSortBy(pub SortBy);

#[derive(gpui::Action)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SetSortOrder(pub SortOrder);

#[derive(gpui::Action)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SetColorMode(pub ColorMode);

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct Go(pub PathBuf);

impl FM {
    pub fn on_set_view_mode(
        &mut self,
        action: &SetViewMode,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.view = action.0;
    }

    pub fn on_set_sort_by(
        &mut self,
        action: &SetSortBy,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.sort.by = action.0;
    }

    pub fn on_set_sort_order(
        &mut self,
        action: &SetSortOrder,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.sort.order = action.0;
    }

    pub fn on_set_color_mode(
        &mut self,
        action: &SetColorMode,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        match action.0 {
            ColorMode::Light => ui::Theme::light().apply(cx),
            ColorMode::Dark => ui::Theme::dark().apply(cx),
        }
    }

    pub fn on_go(&mut self, action: &Go, _win: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        self.active_browser.update(cx, |browser, cx| {
            browser.load(&action.0, cx);
        });
    }
}
