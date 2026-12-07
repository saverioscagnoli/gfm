use traccia::info;
use traccia::warn;

use crate::FM;
use crate::settings::Settings;
use crate::ui;

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SelectAll;

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct SplitPane;

#[derive(gpui::Action)]
#[derive(Debug, Clone, PartialEq)]
#[action(namespace = fm, no_json)]
pub struct ClosePane;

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
    pub fn on_select_all(
        &mut self,
        _: &SelectAll,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.active_browser.update(cx, |browser, cx| {
            browser.select_all(cx);
        });
    }

    pub fn on_split_pane(
        &mut self,
        _: &SplitPane,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let pane = Self::new_browser_pane(win, cx);

        self.active_browser = gpui::Entity::clone(&pane.browser);
        self.panes.push(pane);

        let focus_handle = self.active_browser.read(cx).focus_handle().clone();
        focus_handle.focus(win, cx);

        cx.notify();
        info!("split pane");
    }

    pub fn on_close_pane(
        &mut self,
        _: &ClosePane,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if self.panes.len() == 1 {
            warn!("cannot when there's only one pane");
            return;
        }

        let focused_index = self.panes.iter().position(|pane| {
            pane.browser
                .read(cx)
                .focus_handle()
                .contains_focused(win, cx)
        });

        if let Some(index) = focused_index {
            let closed = self.panes.remove(index);

            if closed.browser == self.active_browser {
                let next_index = index.min(self.panes.len() - 1);
                self.active_browser = gpui::Entity::clone(&self.panes[next_index].browser);

                let focus_handle = self.active_browser.read(cx).focus_handle().clone();
                focus_handle.focus(win, cx);
            }

            cx.notify();
            info!("closed active pane");
        }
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
