use crate::FM;
use crate::settings::Settings;
use crate::ui;

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SplitPane;

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct ToggleShowHidden;

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SetTheme(ui::Theme);

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct ToggleTheme;

impl FM {
    pub fn on_split_pane(
        &mut self,
        _: &SplitPane,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.add_browser(win, cx);
    }

    pub fn on_toggle_show_hidden(
        &mut self,
        _: &ToggleShowHidden,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.show_hidden = !settings.show_hidden
    }

    pub fn on_set_theme(
        &mut self,
        action: &SetTheme,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        action.0.apply(cx);
        win.refresh();
    }

    pub fn on_toggle_theme(
        &mut self,
        _: &ToggleTheme,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let t = cx.global::<ui::Theme>();

        if t.is_dark {
            ui::Theme::light().apply(cx);
        } else {
            ui::Theme::dark().apply(cx);
        }

        win.refresh();
    }
}
