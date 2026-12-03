use gpui_kit as gpui;
use gpui_kit::component::menu::PopupMenuItem;

use gpui::ParentElement;
use gpui::Styled;
use gpui::component::Sizable;
use gpui::component::Size;
use gpui::component::button::Button;
use gpui::component::button::ButtonVariants;
use gpui::component::menu::DropdownMenu;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use gpui::rgb;

use crate::FM;
use crate::actions;
use crate::actions::*;
use crate::assets::menu_icon;

impl FM {
    pub fn topbar(&self) -> impl gpui::IntoElement {
        let show_hidden = self.settings.show_hidden;
        let focus = self.focus.clone();

        div()
            .w_full()
            .h_8()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .px_1()
            .child(
                Button::new("menu-file")
                    .label("File")
                    .ghost()
                    .with_size(Size::Small)
                    .dropdown_menu({
                        let focus = focus.clone();

                        move |menu, win, cx| {
                            menu.action_context(focus.clone())
                                .min_w(px(220.))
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
                                        menu.menu_with_icon(
                                            gpui::SharedString::new("Empty File"),
                                            menu_icon("file.svg"),
                                            Box::new(NewEmptyFile),
                                        )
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
                                )
                        }
                    }),
            )
            .child(
                Button::new("menu-edit")
                    .label("Edit")
                    .ghost()
                    .with_size(Size::Small)
                    .dropdown_menu({
                        let focus = focus.clone();
                        let selected_len = self.selected.len();

                        move |menu, _, _| {
                            menu.action_context(focus.clone())
                                .min_w(px(220.))
                                .menu_with_icon(
                                    gpui::SharedString::new("Cut"),
                                    menu_icon("scissors.svg"),
                                    Box::new(Cut),
                                )
                                .menu_with_icon(
                                    gpui::SharedString::new("Copy"),
                                    menu_icon("copy.svg"),
                                    Box::new(Copy),
                                )
                                .menu_with_icon(
                                    gpui::SharedString::new("Paste"),
                                    menu_icon("paste.svg"),
                                    Box::new(Paste),
                                )
                                .menu_with_icon(
                                    gpui::SharedString::new("Rename"),
                                    menu_icon("pencil.svg"),
                                    Box::new(Rename),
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
                                .menu_with_icon(
                                    gpui::SharedString::new("Unselect All"),
                                    menu_icon("square-dashed-x.svg"),
                                    Box::new(UnselectAll),
                                )
                                .separator()
                                .menu_with_icon(
                                    gpui::SharedString::new("Move to Trash"),
                                    menu_icon("trash.svg"),
                                    Box::new(Trash),
                                )
                                .item(
                                    PopupMenuItem::new("Delete")
                                        .icon(menu_icon("x.svg"))
                                        .action(Box::new(Delete))
                                        .danger(),
                                )
                        }
                    }),
            )
            .child(
                Button::new("menu-view")
                    .label("View")
                    .ghost()
                    .with_size(Size::Small)
                    .dropdown_menu({
                        let focus = focus.clone();
                        let current = self.current.clone();

                        move |menu, _, _| {
                            menu.action_context(focus.clone())
                                .min_w(px(220.))
                                .max_w(px(220.))
                                .menu_with_icon(
                                    gpui::SharedString::new("Refresh"),
                                    menu_icon("refresh.svg"),
                                    Box::new(Refresh),
                                )
                                .separator()
                                .menu_element_with_check(
                                    show_hidden,
                                    Box::new(ToggleHiddenFiles),
                                    |_, _| div().child("Show Hidden Files"),
                                )
                        }
                    }),
            )
            .child(
                Button::new("menu-go")
                    .label("Go")
                    .ghost()
                    .with_size(Size::Small)
                    .dropdown_menu(move |menu, _, _| {
                        menu.action_context(focus.clone())
                            .min_w(px(220.))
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
                            })
                    }),
            )
    }
}
