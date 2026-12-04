use gpui_kit as gpui;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::component::menu::PopupMenuItem;

use gpui::Anchor;
use gpui::ClickEvent;
use gpui::Context;
use gpui::DismissEvent;
use gpui::Entity;
use gpui::Focusable;
use gpui::InteractiveElement;
use gpui::IntoElement;
use gpui::MouseButton;
use gpui::ParentElement;
use gpui::Role;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::Subscription;
use gpui::Window;
use gpui::anchored;
use gpui::component::Selectable;
use gpui::component::Sizable;
use gpui::component::Size;
use gpui::component::button::Button;
use gpui::component::button::ButtonVariants;
use gpui::deferred;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;

use crate::FM;
use crate::actions;
use crate::actions::*;
use crate::assets::check_menu_icon;
use crate::assets::menu_icon;
use crate::assets::radio_menu_icon;
use crate::nav;
use crate::settings::SortingBy;
use crate::settings::SortingOrder;
use crate::settings::View;
use crate::util;

#[derive(Clone, Copy, PartialEq)]
pub enum Menu {
    File,
    Edit,
    View,
    Go,
    Help,
}

pub struct ActiveMenu {
    kind: Menu,
    popup: Entity<PopupMenu>,
    _dismiss: Subscription,
}

impl FM {
    pub fn topbar(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .h_8()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .px_1()
            .id("topbar")
            .role(Role::MenuBar)
            .child(self.menu_trigger(Menu::File, "File", cx))
            .child(self.menu_trigger(Menu::Edit, "Edit", cx))
            .child(self.menu_trigger(Menu::View, "View", cx))
            .child(self.menu_trigger(Menu::Go, "Go", cx))
            .child(self.menu_trigger(Menu::Help, "Help", cx))
    }

    fn menu_trigger(
        &self,
        kind: Menu,
        label: &'static str,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let popup = self.active_menu.as_ref().filter(|menu| menu.kind == kind);

        div()
            .id(label)
            .relative()
            .on_hover(cx.listener(move |this, hovered, window, cx| {
                if *hovered
                    && this
                        .active_menu
                        .as_ref()
                        .is_some_and(|menu| menu.kind != kind)
                {
                    this.open_menu(kind, label, window, cx);
                }
            }))
            .child(
                Button::new("trigger")
                    .label(label)
                    .ghost()
                    .with_size(Size::Small)
                    .open(popup.is_some())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                            this.toggle_menu(kind, label, window, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, event, window, cx| {
                        if !matches!(event, ClickEvent::Mouse(_)) {
                            this.toggle_menu(kind, label, window, cx);
                        }
                    })),
            )
            .when_some(popup, |trigger, menu| {
                trigger.child(deferred(
                    anchored()
                        .anchor(Anchor::TopLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(div().occlude().top_1().child(menu.popup.clone())),
                ))
            })
    }

    fn toggle_menu(
        &mut self,
        kind: Menu,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .active_menu
            .as_ref()
            .is_some_and(|menu| menu.kind == kind)
        {
            self.active_menu = None;
            self.focus.focus(window, cx);
            cx.notify();
        } else {
            self.open_menu(kind, label, window, cx);
        }
    }

    fn open_menu(
        &mut self,
        kind: Menu,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let popup = PopupMenu::build(window, cx, |menu, window, cx| {
            self.build_menu(
                kind,
                menu.accessibility_label(label)
                    .action_context(self.focus.clone()),
                window,
                cx,
            )
        });
        let dismiss = cx.subscribe(&popup, |this, popup, _: &DismissEvent, cx| {
            if this
                .active_menu
                .as_ref()
                .is_some_and(|menu| menu.popup == popup)
            {
                this.active_menu = None;
                cx.notify();
            }
        });
        popup.focus_handle(cx).focus(window, cx);
        self.active_menu = Some(ActiveMenu {
            kind,
            popup,
            _dismiss: dismiss,
        });
        cx.notify();
    }

    fn build_menu(
        &self,
        kind: Menu,
        menu: PopupMenu,
        win: &mut Window,
        cx: &mut Context<PopupMenu>,
    ) -> PopupMenu {
        let menu = menu.min_w(px(220.));
        let settings = self.settings.clone();
        let selcted = self.selected.len();

        match kind {
            Menu::File => menu
                .menu_with_icon(
                    gpui::SharedString::new("New Tab"),
                    menu_icon("table.svg"),
                    Box::new(NewTab),
                )
                .menu_with_icon(
                    gpui::SharedString::new("New Window"),
                    menu_icon("window.svg"),
                    Box::new(NewWindow),
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("New Folder"),
                    menu_icon("folder.svg"),
                    Box::new(NewFolder),
                )
                .submenu_with_icon(
                    Some(menu_icon("file-pen.svg")),
                    "New File",
                    win,
                    cx,
                    |menu, _, _| {
                        let menu = menu.menu_with_icon(
                            "Empty File",
                            menu_icon("file.svg"),
                            Box::new(actions::NewEmptyFile),
                        );

                        nav::list_templates()
                            .unwrap_or_else(|_| Vec::new())
                            .iter()
                            .fold(menu, |menu, template| {
                                menu.menu_with_icon(
                                    template.name(),
                                    menu_icon(template.icon()),
                                    Box::new(actions::NewFromTemplate(template.clone())),
                                )
                            })
                    },
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("Open Terminal Here"),
                    menu_icon("terminal.svg"),
                    Box::new(OpenTerminal),
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("Close Tab"),
                    menu_icon("table.svg"),
                    Box::new(CloseTab),
                )
                .item(
                    PopupMenuItem::new("Close Window")
                        .icon(menu_icon("window-x.svg"))
                        .action(Box::new(CloseWindow))
                        .danger(),
                )
                .item(
                    PopupMenuItem::new("Close All Windows")
                        .icon(menu_icon("door-open.svg"))
                        .action(Box::new(CloseAllWindows))
                        .danger(),
                ),
            Menu::Edit => menu
                .menu_with_icon_and_disabled(
                    gpui::SharedString::new("Cut"),
                    menu_icon("scissors.svg"),
                    Box::new(Cut),
                    self.selected.len() == 0,
                )
                .menu_with_icon_and_disabled(
                    gpui::SharedString::new("Copy"),
                    menu_icon("copy.svg"),
                    Box::new(Copy),
                    self.selected.len() == 0,
                )
                .menu_with_icon_and_disabled(
                    gpui::SharedString::new("Paste"),
                    menu_icon("paste.svg"),
                    Box::new(Paste),
                    !util::clipboard_has_paths(),
                )
                .menu_with_icon_and_disabled(
                    gpui::SharedString::new("Rename"),
                    menu_icon("pencil.svg"),
                    Box::new(Rename),
                    self.selected.len() != 1,
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("Select All Entries"),
                    menu_icon("wand.svg"),
                    Box::new(SelectAll),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Invert Selection"),
                    menu_icon("squares-exclude.svg"),
                    Box::new(InvertSelection),
                )
                .menu_with_icon_and_disabled(
                    gpui::SharedString::new("Unselect All"),
                    menu_icon("square-dashed-x.svg"),
                    Box::new(UnselectAll),
                    self.selected.len() == 0,
                )
                .separator()
                .menu_with_icon_and_disabled(
                    gpui::SharedString::new("Move to Trash"),
                    menu_icon("trash.svg"),
                    Box::new(Trash),
                    self.selected.len() == 0,
                )
                .item(
                    PopupMenuItem::new("Delete")
                        .icon(menu_icon("x.svg"))
                        .action(Box::new(Delete))
                        .disabled(self.selected.len() == 0)
                        .danger(),
                ),
            Menu::View => menu
                .max_w(px(220.))
                .menu_with_icon(
                    gpui::SharedString::new("Refresh"),
                    menu_icon("refresh.svg"),
                    Box::new(Refresh),
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("Show Hidden Files"),
                    check_menu_icon(settings.show_hidden),
                    Box::new(ToggleHiddenFiles),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Show Thumbnails"),
                    check_menu_icon(settings.show_thumbnails),
                    Box::new(ToggleThumbnails),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Show Checkboxes"),
                    check_menu_icon(settings.show_checkboxes),
                    Box::new(ToggleCheckboxes),
                )
                .submenu_with_icon(
                    Some(menu_icon("binocular.svg")),
                    gpui::SharedString::new("Sorting"),
                    win,
                    cx,
                    move |menu, _, _| {
                        menu.menu_with_icon(
                            gpui::SharedString::new("By Name"),
                            radio_menu_icon(settings.sorting == SortingBy::Name),
                            Box::new(SetSortingBy(SortingBy::Name)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Size"),
                            radio_menu_icon(settings.sorting == SortingBy::Size),
                            Box::new(SetSortingBy(SortingBy::Size)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Type"),
                            radio_menu_icon(settings.sorting == SortingBy::Type),
                            Box::new(SetSortingBy(SortingBy::Type)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Modification Date"),
                            radio_menu_icon(settings.sorting == SortingBy::ModificationDate),
                            Box::new(SetSortingBy(SortingBy::ModificationDate)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Creation Date"),
                            radio_menu_icon(settings.sorting == SortingBy::CreationDate),
                            Box::new(SetSortingBy(SortingBy::CreationDate)),
                        )
                        .separator()
                        .menu_with_icon(
                            gpui::SharedString::new("Ascending"),
                            radio_menu_icon(settings.sorting_order == SortingOrder::Ascending),
                            Box::new(SetSortingOrder(SortingOrder::Ascending)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("Descending"),
                            radio_menu_icon(settings.sorting_order == SortingOrder::Descending),
                            Box::new(SetSortingOrder(SortingOrder::Descending)),
                        )
                        .separator()
                        .menu_with_icon(
                            gpui::SharedString::new("Folders First"),
                            check_menu_icon(settings.folders_first),
                            Box::new(ToggleFoldersFirst),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("Hidden First"),
                            check_menu_icon(settings.hidden_first),
                            Box::new(ToggleHiddenFirst),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("Case Sensitive"),
                            check_menu_icon(settings.case_sensitive),
                            Box::new(ToggleCaseSensitive),
                        )
                    },
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("List View"),
                    radio_menu_icon(settings.view == View::List),
                    Box::new(SetView(View::List)),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Compact View"),
                    radio_menu_icon(settings.view == View::Compact),
                    Box::new(SetView(View::Compact)),
                ),
            Menu::Go => menu
                .menu_with_icon(
                    gpui::SharedString::new("Up"),
                    menu_icon("arrowup.svg"),
                    Box::new(GoUp),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Back"),
                    menu_icon("arrowleft.svg"),
                    Box::new(GoBack),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Forward"),
                    menu_icon("arrowright.svg"),
                    Box::new(GoForward),
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("Search Current Folder"),
                    menu_icon("search-local.svg"),
                    Box::new(ToggleSearch(SearchScope::Local)),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Search all files"),
                    menu_icon("search.svg"),
                    Box::new(ToggleSearch(SearchScope::Global)),
                )
                .separator()
                .when_some(dirs::home_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Home"),
                        menu_icon("home.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::desktop_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Desktop"),
                        menu_icon("desktop.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::document_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Documents"),
                        menu_icon("documents.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::download_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Downloads"),
                        menu_icon("downloads.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::audio_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Music"),
                        menu_icon("music.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::picture_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Pictures"),
                        menu_icon("pictures.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::public_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Public"),
                        menu_icon("public.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::template_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Templates"),
                        menu_icon("templates.svg"),
                        Box::new(actions::Go(path)),
                    )
                })
                .when_some(dirs::video_dir(), |menu, path| {
                    menu.menu_with_icon(
                        gpui::SharedString::new("Videos"),
                        menu_icon("videos.svg"),
                        Box::new(actions::Go(path)),
                    )
                }),

            Menu::Help => menu.menu_with_icon(
                gpui::SharedString::new("About"),
                menu_icon("info.svg"),
                Box::new(NewWindow),
            ),
        }
    }
}
