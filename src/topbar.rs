use std::ops::Div;

use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Sizable;
use gpui_kit::component::Size;
use gpui_kit::component::button::Button;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::px;
use gpui_kit::rgb;
use nix::libc::ethhdr;

use crate::FM;
use crate::actions;
use crate::actions::*;
use crate::assets::menu_icon;

const MENU_ICON_GAP: f32 = 8.0;

impl FM {
    pub fn topbar(&self) -> impl gpui_kit::IntoElement {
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
                                .submenu_with_icon(
                                    Some(menu_icon("plus.svg")),
                                    "Create",
                                    win,
                                    cx,
                                    |menu, _, _| {
                                        menu.menu_element_with_icon(
                                            menu_icon("file.svg"),
                                            Box::new(NewEmptyFile),
                                            |_, _| div().pl(px(MENU_ICON_GAP)).child("New File"),
                                        )
                                        .menu_element_with_icon(
                                            menu_icon("folder.svg"),
                                            Box::new(NewFolder),
                                            |_, _| div().pl(px(MENU_ICON_GAP)).child("New Folder"),
                                        )
                                    },
                                )
                                .separator()
                                .menu_element_with_icon(
                                    menu_icon("door-open.svg").text_color(rgb(0xf87171)),
                                    Box::new(Quit),
                                    |_, _| {
                                        div()
                                            .pl(px(MENU_ICON_GAP))
                                            .text_color(rgb(0xf87171))
                                            .child("Quit")
                                    },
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

                        move |menu, _, cx| {
                            menu.action_context(focus.clone())
                                .min_w(px(220.))
                                .menu_element_with_icon(
                                    menu_icon("scissors.svg"),
                                    Box::new(Cut),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Cut"),
                                )
                                .menu_element_with_icon(
                                    menu_icon("copy.svg"),
                                    Box::new(Copy),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Copy"),
                                )
                                .menu_element_with_icon(
                                    menu_icon("paste.svg"),
                                    Box::new(Paste),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Paste"),
                                )
                                .separator()
                                .menu_element_with_icon(
                                    menu_icon("pencil.svg"),
                                    Box::new(Rename),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Rename"),
                                )
                                .menu_element_with_icon(
                                    menu_icon("trash.svg"),
                                    Box::new(Delete),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Move to trash"),
                                )
                                .menu_element_with_icon(
                                    menu_icon("trash.svg").text_color(rgb(0xf87171)),
                                    Box::new(Delete),
                                    |_, _| {
                                        div()
                                            .pl(px(MENU_ICON_GAP))
                                            .child("Delete")
                                            .text_color(rgb(0xf87171))
                                    },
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
                                .menu_element_with_icon(
                                    menu_icon("refresh.svg"),
                                    Box::new(Go(current.clone())),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Refresh"),
                                )
                                .separator()
                                .menu_element_with_check(
                                    show_hidden,
                                    Box::new(ToggleHiddenFiles),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Show Hidden Files"),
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
                            .menu_element_with_icon(
                                menu_icon("arrowup.svg"),
                                Box::new(GoUp),
                                |_, _| div().pl(px(MENU_ICON_GAP)).child("Up"),
                            )
                            .menu_element_with_icon(
                                menu_icon("arrowleft.svg"),
                                Box::new(GoBack),
                                |_, _| div().pl(px(MENU_ICON_GAP)).child("Back"),
                            )
                            .menu_element_with_icon(
                                menu_icon("arrowright.svg"),
                                Box::new(GoForward),
                                |_, _| div().pl(px(MENU_ICON_GAP)).child("Forward"),
                            )
                            .separator()
                            .when_some(dirs::home_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("home.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Home"),
                                )
                            })
                            .when_some(dirs::desktop_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("desktop.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Desktop"),
                                )
                            })
                            .when_some(dirs::document_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("documents.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Documents"),
                                )
                            })
                            .when_some(dirs::download_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("downloads.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Downloads"),
                                )
                            })
                            .when_some(dirs::audio_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("music.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Music"),
                                )
                            })
                            .when_some(dirs::picture_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("pictures.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Pictures"),
                                )
                            })
                            .when_some(dirs::public_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("public.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Public"),
                                )
                            })
                            .when_some(dirs::template_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("templates.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Templates"),
                                )
                            })
                            .when_some(dirs::video_dir(), |menu, path| {
                                menu.menu_element_with_icon(
                                    menu_icon("videos.svg"),
                                    Box::new(actions::Go(path)),
                                    |_, _| div().pl(px(MENU_ICON_GAP)).child("Videos"),
                                )
                            })
                    }),
            )
    }
}
