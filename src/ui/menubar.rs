use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;

use crate::ui::Menu;
use crate::ui::Theme;

#[derive(gpui::IntoElement)]
pub struct MenuBar {
    id: gpui::ElementId,
    menus: Vec<(gpui::SharedString, Menu)>,
    action_target: Option<gpui::FocusHandle>,
}

impl MenuBar {
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            id: id.into(),
            menus: Vec::new(),
            action_target: None,
        }
    }

    /// Route menu commands and resolve their key bindings in this view.
    pub fn action_target(mut self, target: &gpui::FocusHandle) -> Self {
        self.action_target = Some(target.clone());
        self
    }

    pub fn menu(mut self, title: impl Into<gpui::SharedString>, menu: Menu) -> Self {
        self.menus.push((title.into(), menu));
        self
    }
}

impl gpui::RenderOnce for MenuBar {
    fn render(self, win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let active = win.use_keyed_state(self.id.clone(), cx, |_, _| None::<usize>);
        let active_index = *active.read(cx);
        let theme = *cx.global::<Theme>();

        let menus = self
            .menus
            .into_iter()
            .enumerate()
            .map(|(index, (title, menu))| {
                let is_open = active_index == Some(index);
                let click_state = active.clone();
                let hover_state = active.clone();

                let label = div()
                    .id(("menu-title", index))
                    .flex()
                    .items_center()
                    .h(px(24.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .text_sm()
                    .cursor_default()
                    .child(title)
                    .when_else(
                        is_open,
                        |label| label.bg(theme.surface_hover),
                        |label| label.hover(|s| s.bg(theme.surface_hover)),
                    )
                    .on_mouse_down(gpui::MouseButton::Left, move |_, win, cx| {
                        win.prevent_default();
                        cx.stop_propagation();
                        click_state.update(cx, |active, cx| {
                            // An outside-press handler may already have cleared the open menu.
                            *active = if is_open { None } else { Some(index) };
                            cx.notify();
                        });
                    })
                    .on_hover(move |entered, _, cx| {
                        if *entered {
                            hover_state.update(cx, |active, cx| {
                                if active.is_some() && *active != Some(index) {
                                    *active = Some(index);
                                    cx.notify();
                                }
                            });
                        }
                    });

                div()
                    .id(("menu-slot", index))
                    .relative()
                    .child(label)
                    .when(is_open, |slot| {
                        let dismiss_state = active.clone();
                        let menu = match &self.action_target {
                            Some(target) => menu.action_target(target),
                            None => menu,
                        };

                        let panel = menu.on_dismiss(move |_, _, cx| {
                            dismiss_state.update(cx, |active, cx| {
                                if *active == Some(index) {
                                    *active = None;
                                    cx.notify();
                                }
                            });
                        });

                        slot.child(
                            div().absolute().left_0().top_full().child(gpui::deferred(
                                gpui::anchored()
                                    .snap_to_window_with_margin(px(4.))
                                    .child(panel),
                            )),
                        )
                    })
            });

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(4.))
            .text_color(theme.foreground)
            .children(menus)
    }
}
