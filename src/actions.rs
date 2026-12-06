use traccia::info;

use crate::FM;
use crate::ui;

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SetTheme(ui::Theme);

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct ToggleTheme;

impl FM {
    pub fn on_set_theme(
        &mut self,
        action: &SetTheme,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        action.0.apply(cx);
    }

    pub fn on_toggle_theme(
        &mut self,
        _: &ToggleTheme,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let t = cx.global::<ui::Theme>();

        if t.is_dark {
            ui::Theme::light().apply(cx);
        } else {
            ui::Theme::dark().apply(cx);
        }
    }
}
