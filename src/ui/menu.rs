use std::cell::Cell;
use std::rc::Rc;

use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;

use crate::assets::Icon;
use crate::ui::Theme;

const PANEL_MIN_WIDTH: gpui::Pixels = px(200.);
const PANEL_PADDING: gpui::Pixels = px(3.);
const PANEL_BORDER: gpui::Pixels = px(1.);
const FLYOUT_GAP: gpui::Pixels = px(4.);
const WINDOW_MARGIN: gpui::Pixels = px(4.);

fn format_shortcut_stroke(mut stroke: &str) -> String {
    let mut label = String::new();

    loop {
        let next = stroke
            .split_once('-')
            .filter(|(part, rest)| !part.is_empty() && !rest.is_empty());

        let part = next.map_or(stroke, |(part, _)| part);
        let mut chars = part.chars();

        if let Some(first) = chars.next() {
            label.extend(first.to_uppercase());
            label.push_str(chars.as_str());
        }

        match next {
            Some((_, rest)) => {
                label.push('+');
                stroke = rest;
            }
            None => return label,
        }
    }
}

enum MenuRow {
    Item {
        icon: Option<Icon>,
        label: gpui::SharedString,
        action: Box<dyn gpui::Action>,
        danger: bool,
        disabled: bool,
    },
    Separator,
    SectionTitle(gpui::SharedString),
    Submenu {
        icon: Icon,
        label: gpui::SharedString,
        menu: Menu,
        disabled: bool,
    },
}

type DismissHandler = Rc<dyn Fn(&(), &mut gpui::Window, &mut gpui::App)>;
type PanelBounds = Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>;

#[derive(Clone, Copy)]
struct OpenSubmenu {
    index: usize,
    opens_left: bool,
}

#[derive(Default)]
#[derive(gpui::IntoElement)]
pub struct Menu {
    rows: Vec<MenuRow>,
    on_dismiss: Option<DismissHandler>,
    action_target: Option<gpui::FocusHandle>,
}

impl Menu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn action_target(mut self, target: &gpui::FocusHandle) -> Self {
        self.action_target = Some(target.clone());
        self
    }

    pub fn item(
        self,
        icon: &'static str,
        label: impl Into<gpui::SharedString>,
        action: impl gpui::Action,
    ) -> Self {
        self.push_item(Some(Icon::new(icon)), label, action)
    }

    pub fn items<L, A>(self, items: impl IntoIterator<Item = (&'static str, L, A)>) -> Self
    where
        L: Into<gpui::SharedString>,
        A: gpui::Action,
    {
        items.into_iter().fold(self, |menu, (icon, label, action)| {
            menu.item(icon, label, action)
        })
    }

    pub fn check_item(
        self,
        checked: bool,
        label: impl Into<gpui::SharedString>,
        action: impl gpui::Action,
    ) -> Self {
        self.push_item(checked.then(|| Icon::new("check")), label, action)
    }

    pub fn radio_item(
        self,
        selected: bool,
        label: impl Into<gpui::SharedString>,
        action: impl gpui::Action,
    ) -> Self {
        self.push_item(selected.then(|| Icon::new("dot")), label, action)
    }

    fn push_item(
        mut self,
        icon: Option<Icon>,
        label: impl Into<gpui::SharedString>,
        action: impl gpui::Action,
    ) -> Self {
        self.rows.push(MenuRow::Item {
            icon,
            label: label.into(),
            action: Box::new(action),
            danger: false,
            disabled: false,
        });

        self
    }

    pub fn danger(mut self) -> Self {
        if let Some(MenuRow::Item { danger, .. }) = self.rows.last_mut() {
            *danger = true;
        }

        self
    }

    pub fn disabled(mut self, value: bool) -> Self {
        if let Some(MenuRow::Item { disabled, .. } | MenuRow::Submenu { disabled, .. }) =
            self.rows.last_mut()
        {
            *disabled = value;
        }

        self
    }

    pub fn submenu(
        mut self,
        icon: &'static str,
        label: impl Into<gpui::SharedString>,
        menu: Menu,
    ) -> Self {
        self.rows.push(MenuRow::Submenu {
            icon: Icon::new(icon).size(px(16.)),
            label: label.into(),
            menu,
            disabled: false,
        });

        self
    }

    pub fn separator(mut self) -> Self {
        self.rows.push(MenuRow::Separator);
        self
    }

    pub fn section_title(mut self, title: impl Into<gpui::SharedString>) -> Self {
        self.rows.push(MenuRow::SectionTitle(title.into()));
        self
    }

    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&(), &mut gpui::Window, &mut gpui::App) + 'static,
    ) -> Self {
        let previous = self.on_dismiss.take();

        self.on_dismiss = Some(Rc::new(move |event, win, cx| {
            if let Some(previous) = &previous {
                previous(event, win, cx);
            }
            handler(event, win, cx);
        }));

        self
    }

    fn row(
        index: usize,
        icon: Option<Icon>,
        label: gpui::SharedString,
        theme: &Theme,
        danger: bool,
        disabled: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let (text, hover, pressed) = if danger {
            (
                theme.danger,
                gpui::Rgba {
                    a: 0.14,
                    ..theme.danger_hover
                },
                gpui::Rgba {
                    a: 0.22,
                    ..theme.danger_pressed
                },
            )
        } else {
            (theme.foreground, theme.surface_hover, theme.surface_pressed)
        };

        let text = if disabled {
            theme.muted_foreground
        } else {
            text
        };

        div()
            .id(("menu-row", index))
            .flex()
            .items_center()
            .h(px(28.))
            .gap(px(8.))
            .px(px(8.))
            .rounded(px(4.))
            .text_color(text)
            .when_else(
                disabled,
                |row| row.cursor_default(),
                |row| {
                    row.cursor_pointer()
                        .hover(|s| s.bg(hover))
                        .active(|s| s.bg(pressed))
                },
            )
            .child(
                div()
                    .flex_none()
                    .size(px(16.))
                    .opacity(if icon.is_some() { 1.0 } else { 0.0 })
                    .child(
                        icon.unwrap_or_else(|| Icon::new("check"))
                            .size(px(16.))
                            .color(text),
                    ),
            )
            .child(div().flex_1().whitespace_nowrap().child(label))
    }

    fn panel(
        self,
        depth: usize,
        frame: &mut MenuFrame,
        dismiss: DismissHandler,
        win: &gpui::Window,
        inherited_target: Option<&gpui::FocusHandle>,
    ) -> gpui::Div {
        let target = self.action_target.as_ref().or(inherited_target);
        let theme = frame.theme;
        let bounds: PanelBounds = Rc::new(Cell::new(None));

        frame.panels.push(bounds.clone());

        let measured = bounds.clone();

        let mut panel = div()
            .relative()
            .occlude()
            .min_w(PANEL_MIN_WIDTH)
            .flex()
            .flex_col()
            .p(PANEL_PADDING)
            .rounded_md()
            .shadow_md()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_sm()
            .line_height(px(18.))
            .text_color(theme.foreground)
            .child(
                gpui::canvas(
                    move |bounds, _, _| measured.set(Some(bounds)),
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            );

        for (index, row) in self.rows.into_iter().enumerate() {
            panel =
                match row {
                    MenuRow::Item {
                        icon,
                        label,
                        action,
                        danger,
                        disabled,
                    } => {
                        let state = frame.state.clone();
                        let dismiss = dismiss.clone();
                        let binding = match target {
                            Some(handle) => win
                                .highest_precedence_binding_for_action_in(action.as_ref(), handle),
                            None => win.highest_precedence_binding_for_action(action.as_ref()),
                        };

                        let item = Self::row(index, icon, label, &theme, danger, disabled)
                            .when_some(binding, |item, binding| {
                                let shortcut = binding
                                    .keystrokes()
                                    .iter()
                                    .map(|stroke| {
                                        format_shortcut_stroke(
                                            &stroke.unparse(gpui::OperatingSystem::Linux),
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join(" ");

                                item.child(
                                    div()
                                        .flex_none()
                                        .whitespace_nowrap()
                                        .text_size(px(11.))
                                        .text_color(theme.muted_foreground)
                                        .child(shortcut),
                                )
                            });

                        let target = target.cloned();

                        panel.child(
                            item.on_hover(move |entered, _, cx| {
                                if *entered && state.read(cx).len() > depth {
                                    state.update(cx, |path, cx| {
                                        path.truncate(depth);
                                        cx.notify();
                                    });
                                }
                            })
                            .on_click(move |_, win, cx| {
                                cx.stop_propagation();
                                if disabled {
                                    return;
                                }

                                dismiss(&(), win, cx);

                                let action = action.boxed_clone();

                                if let Some(target) = target.clone() {
                                    win.defer(cx, move |win, cx| {
                                        target.dispatch_action(action.as_ref(), win, cx);
                                    });
                                } else {
                                    win.dispatch_action(action, cx);
                                }
                            }),
                        )
                    }
                    MenuRow::Submenu {
                        icon,
                        label,
                        menu,
                        disabled,
                    } => {
                        let state = frame.state.clone();
                        let bounds = bounds.clone();
                        let open = frame
                            .path
                            .get(depth)
                            .copied()
                            .filter(|s| s.index == index && !disabled);

                        let show = move |win: &gpui::Window, cx: &mut gpui::App| {
                            if disabled {
                                if state.read(cx).len() > depth {
                                    state.update(cx, |path, cx| {
                                        path.truncate(depth);
                                        cx.notify();
                                    });
                                }
                                return;
                            }

                            if state.read(cx).get(depth).is_some_and(|s| s.index == index) {
                                return;
                            }

                            let opens_left = bounds.get().is_some_and(|b| {
                                let right_space = win.viewport_size().width - b.right();
                                right_space < PANEL_MIN_WIDTH + FLYOUT_GAP + WINDOW_MARGIN
                                    && b.left() > right_space
                            });

                            state.update(cx, |path, cx| {
                                path.truncate(depth);
                                path.push(OpenSubmenu { index, opens_left });
                                cx.notify();
                            });
                        };

                        let on_hover = show.clone();
                        let trigger = Self::row(index, Some(icon), label, &theme, false, disabled)
                            .child(
                                Icon::new("chevron-right")
                                    .size(px(12.))
                                    .color(theme.muted_foreground),
                            )
                            .on_hover(move |entered, win, cx| {
                                if *entered {
                                    on_hover(win, cx);
                                }
                            })
                            .on_click(move |_, win, cx| {
                                cx.stop_propagation();
                                show(win, cx);
                            })
                            .when(open.is_some(), |trigger| trigger.bg(theme.surface_hover));

                        let slot = div()
                            .id(("submenu-slot", index))
                            .relative()
                            .child(trigger)
                            .when_some(open, |slot, open| {
                                let child_dismiss: DismissHandler = match menu.on_dismiss.clone() {
                                    Some(handler) => {
                                        let parent = dismiss.clone();
                                        Rc::new(move |event, win, cx| {
                                            handler(event, win, cx);
                                            parent(event, win, cx);
                                        })
                                    }
                                    None => dismiss.clone(),
                                };

                                let child =
                                    menu.panel(depth + 1, frame, child_dismiss, win, target);
                                let flyout = div().absolute().top_0();
                                let offset = PANEL_PADDING + PANEL_BORDER + FLYOUT_GAP;

                                let flyout = if open.opens_left {
                                    flyout.right_full().mr(offset)
                                } else {
                                    flyout.left_full().ml(offset)
                                };

                                let corner = if open.opens_left {
                                    gpui::Anchor::TopRight
                                } else {
                                    gpui::Anchor::TopLeft
                                };

                                slot.child(
                                    flyout.child(
                                        gpui::anchored()
                                            .anchor(corner)
                                            .snap_to_window_with_margin(WINDOW_MARGIN)
                                            .child(child),
                                    ),
                                )
                            });

                        panel.child(slot)
                    }
                    MenuRow::Separator => panel.child(
                        div()
                            .mx(-PANEL_PADDING)
                            .my(px(3.))
                            .h(px(1.))
                            .bg(theme.border),
                    ),
                    MenuRow::SectionTitle(title) => panel.child(
                        div()
                            .px_2()
                            .py(px(2.))
                            .text_xs()
                            .line_height(px(15.))
                            .text_color(theme.muted_foreground)
                            .child(title),
                    ),
                };
        }

        panel
    }
}

struct MenuFrame {
    theme: Theme,
    state: gpui::Entity<Vec<OpenSubmenu>>,
    path: Vec<OpenSubmenu>,
    panels: Vec<PanelBounds>,
}

impl gpui::RenderOnce for Menu {
    fn render(self, win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let state = win.use_state(cx, |_, _| Vec::<OpenSubmenu>::new());
        let mut frame = MenuFrame {
            theme: *cx.global::<Theme>(),
            path: state.read(cx).clone(),
            state: state.clone(),
            panels: Vec::new(),
        };

        let mut menu = self;
        let on_dismiss = menu.on_dismiss.take();
        let dismiss: DismissHandler = Rc::new(move |event, win, cx| {
            state.update(cx, |path, cx| {
                path.clear();
                cx.notify();
            });

            if let Some(handler) = &on_dismiss {
                handler(event, win, cx);
            }
        });

        let focused = win.focused(cx);
        let panel = menu.panel(0, &mut frame, dismiss.clone(), win, focused.as_ref());
        let panels = frame.panels;

        panel.on_mouse_down_out(move |event, win, cx| {
            let inside = panels.iter().any(|panel| {
                panel
                    .get()
                    .is_some_and(|bounds| bounds.contains(&event.position))
            });

            if !inside {
                dismiss(&(), win, cx);
            }
        })
    }
}
