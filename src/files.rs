use gpui_kit as gpui;
use gpui_kit::AppContext;
use gpui_kit::ExternalDragPayload;
use gpui_kit::FileDragPaths;
use gpui_kit::IntoElement;
use gpui_kit::StyledImage;
use gpui_kit::component::menu::PopupMenuItem;

use std::ops::Range;

use gpui_kit::InteractiveElement;
use gpui_kit::ParentElement;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::base::CheckboxState;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::px;
use gpui_kit::rgb;
use traccia::error;

use crate::FM;
use crate::actions;
use crate::actions::SearchScope;
use crate::assets::check_menu_icon;
use crate::assets::icon;
use crate::assets::menu_icon;
use crate::assets::radio_menu_icon;
use crate::drag::FileDragPreview;
use crate::headers;
use crate::nav;
use crate::settings::SortingBy;
use crate::settings::SortingOrder;
use crate::settings::View;
use crate::ui;
use crate::util;

impl FM {
    fn entry(
        &self,
        cx: &mut gpui_kit::Context<Self>,
        en: &nav::Entry,
    ) -> impl gpui::IntoElement + use<> {
        let path = en.path().to_path_buf();
        let is_dir = en.is_dir();
        let selected = self.selected.contains(en.path());
        let selected_n = self.selected.len();
        let drag_paths = FileDragPaths::new(if selected {
            self.visible_entries()
                .iter()
                .filter(|e| self.selected.contains(e.path()))
                .map(|e| (e.path().to_path_buf(), e.is_dir()))
                .collect::<Vec<_>>()
        } else {
            vec![(en.path().to_path_buf(), en.is_dir())]
        });

        let thumb = self.thumbs.get(en.path()).cloned();

        div()
            .id(format!("e-{}", en.path().display()))
            .w_full()
            .h_12()
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .hover(|style| {
                if !selected {
                    style.bg(rgb(0x252525))
                } else {
                    style
                }
            })
            .when(selected, |el| el.bg(rgb(0x363636)))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener({
                    let path = en.path().to_path_buf();

                    move |this, _, _, cx| {
                        if !this.selected.contains(&path) {
                            this.selected.clear();
                            this.selected.insert(path.clone());
                            cx.notify();
                        }
                    }
                }),
            )
            .on_click(
                cx.listener(move |this, ev: &gpui_kit::ClickEvent, win, cx| {
                    cx.stop_propagation();

                    if ev.modifiers().control && ev.standard_click() {
                        if selected {
                            this.selected.remove(&path);
                        } else {
                            this.selected.insert(path.clone());
                        }
                        return;
                    }

                    if ev.click_count() == 2 {
                        if is_dir {
                            if let Err(e) = this.navigate(&path, win, cx) {
                                error!("{}", e);
                            }
                        } else {
                            win.dispatch_action(Box::new(actions::Open(path.clone())), cx);
                        }
                    } else if ev.click_count() == 1 {
                        this.selected.clear();
                        this.selected.insert(path.clone());
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap_4()
                    .when(self.settings.show_checkboxes, |d| {
                        d.child(
                            ui::checkbox(
                                format!("e-checkbox-{}", en.path().display()),
                                selected,
                                cx,
                            )
                            .on_change({
                                let path = en.path().to_path_buf();
                                let entity = cx.entity().downgrade();

                                move |state, _, _, cx| {
                                    cx.stop_propagation();

                                    let _ = entity.update(cx, |this, cx| {
                                        if state == CheckboxState::Checked {
                                            this.selected.insert(path.clone());
                                        } else {
                                            this.selected.remove(&path);
                                        }

                                        cx.notify();
                                    });
                                }
                            }),
                        )
                    })
                    .child(
                        div()
                            .flex_shrink_0()
                            .size(px(32.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(match thumb {
                                Some(image) => gpui::img(image)
                                    .size(px(32.))
                                    .object_fit(gpui::ObjectFit::Cover)
                                    .rounded_sm()
                                    .into_any_element(),
                                None => icon(en.icon()).size(px(32.)).into_any_element(),
                            }),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .child(en.name().to_owned()),
                    ),
            )
            .child(
                div()
                    .w(px(headers::SIZE_WIDTH))
                    .flex_shrink_0()
                    .child(util::format_size(en.size())),
            )
            .child(
                div()
                    .w(px(headers::TYPE_WIDTH))
                    .flex_shrink_0()
                    .truncate()
                    .child(en.kind().to_string()),
            )
            .child(
                div()
                    .w(px(headers::MODIFIED_WIDTH))
                    .flex_shrink_0()
                    .child(util::format_time(en.modified())),
            )
            .on_drag(drag_paths, |paths, _, _, cx| {
                cx.new(|_| FileDragPreview {
                    count: paths.entries().len(),
                })
            })
            .external_drag_payload::<FileDragPaths>(|paths, _, _| {
                Some(ExternalDragPayload::Files(paths.clone()))
            })
            .context_menu(move |menu, _, _| {
                menu.menu_with_icon(
                    gpui::SharedString::new("Cut"),
                    menu_icon("scissors.svg"),
                    Box::new(actions::Cut),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Copy"),
                    menu_icon("copy.svg"),
                    Box::new(actions::Copy),
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("Rename"),
                    menu_icon("pencil.svg"),
                    Box::new(actions::Rename),
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("Move to Trash"),
                    menu_icon("trash.svg"),
                    Box::new(actions::Trash),
                )
                .item(
                    PopupMenuItem::new("Delete")
                        .icon(menu_icon("x.svg"))
                        .action(Box::new(actions::Delete))
                        .danger(),
                )
                .when(selected_n == 1, |d| {
                    d.separator().menu_with_icon(
                        "Properties",
                        menu_icon("info.svg"),
                        Box::new(actions::CloseAllWindows),
                    )
                })
            })
    }

    fn visible_entries(&self) -> &[nav::Entry] {
        match self.search_scope {
            Some(SearchScope::Global) => &self.search_results,
            _ => &self.entries,
        }
    }

    pub(crate) fn visible_indices(&self, cx: &gpui_kit::Context<Self>) -> Vec<usize> {
        let query = match self.search_scope {
            Some(SearchScope::Local) => self.search.read(cx).value().to_lowercase(),
            _ => String::new(),
        };

        self.visible_entries()
            .iter()
            .enumerate()
            .filter(|(_, entry)| self.settings.show_hidden || !entry.is_hidden())
            .filter(|(_, entry)| query.is_empty() || entry.name().to_lowercase().contains(&query))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn files(
        &self,
        indices: Vec<usize>,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        let settings = self.settings.clone();

        div()
            .id("files-wrapper")
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(
                gpui::uniform_list(
                    "files",
                    indices.len(),
                    cx.processor(move |this, range: Range<usize>, _window, cx| {
                        range
                            .map(|i| this.entry(cx, &this.visible_entries()[indices[i]]))
                            .collect::<Vec<_>>()
                    }),
                )
                .track_scroll(&self.files_scroll)
                .size_full(),
            )
            .vertical_scrollbar(&self.files_scroll)
            .on_click(cx.listener(|this, _, _, _| {
                this.selected.clear();
            }))
            .context_menu(move |menu, win, cx| {
                menu.menu_with_icon(
                    "New Folder",
                    menu_icon("folder.svg"),
                    Box::new(actions::NewFolder),
                )
                .submenu_with_icon(
                    Some(menu_icon("file-pen.svg")),
                    "New File",
                    win,
                    cx,
                    move |menu, _, _| {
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
                .menu_with_icon_and_disabled(
                    "Paste",
                    menu_icon("paste.svg"),
                    Box::new(actions::Paste),
                    !util::clipboard_has_paths(),
                )
                .separator()
                .menu_with_icon(
                    "Show Hidden Files",
                    check_menu_icon(settings.show_hidden),
                    Box::new(actions::ToggleHiddenFiles),
                )
                .submenu_with_icon(
                    Some(menu_icon("binocular.svg")),
                    "Sorting",
                    win,
                    cx,
                    move |menu, _, _| {
                        menu.menu_with_icon(
                            gpui::SharedString::new("By Name"),
                            radio_menu_icon(settings.sorting == SortingBy::Name),
                            Box::new(actions::SetSortingBy(SortingBy::Name)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Size"),
                            radio_menu_icon(settings.sorting == SortingBy::Size),
                            Box::new(actions::SetSortingBy(SortingBy::Size)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Type"),
                            radio_menu_icon(settings.sorting == SortingBy::Type),
                            Box::new(actions::SetSortingBy(SortingBy::Type)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Modification Date"),
                            radio_menu_icon(settings.sorting == SortingBy::ModificationDate),
                            Box::new(actions::SetSortingBy(SortingBy::ModificationDate)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("By Creation Date"),
                            radio_menu_icon(settings.sorting == SortingBy::CreationDate),
                            Box::new(actions::SetSortingBy(SortingBy::CreationDate)),
                        )
                        .separator()
                        .menu_with_icon(
                            gpui::SharedString::new("Ascending"),
                            radio_menu_icon(settings.sorting_order == SortingOrder::Ascending),
                            Box::new(actions::SetSortingOrder(SortingOrder::Ascending)),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("Descending"),
                            radio_menu_icon(settings.sorting_order == SortingOrder::Descending),
                            Box::new(actions::SetSortingOrder(SortingOrder::Descending)),
                        )
                        .separator()
                        .menu_with_icon(
                            gpui::SharedString::new("Folders First"),
                            check_menu_icon(settings.folders_first),
                            Box::new(actions::ToggleFoldersFirst),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("Hidden First"),
                            check_menu_icon(settings.hidden_first),
                            Box::new(actions::ToggleHiddenFirst),
                        )
                        .menu_with_icon(
                            gpui::SharedString::new("Case Sensitive"),
                            check_menu_icon(settings.case_sensitive),
                            Box::new(actions::ToggleCaseSensitive),
                        )
                    },
                )
                .separator()
                .menu_with_icon(
                    gpui::SharedString::new("List View"),
                    radio_menu_icon(settings.view == View::List),
                    Box::new(actions::SetView(View::List)),
                )
                .menu_with_icon(
                    gpui::SharedString::new("Compact View"),
                    radio_menu_icon(settings.view == View::Compact),
                    Box::new(actions::SetView(View::Compact)),
                )
                .separator()
                .menu_with_icon(
                    "Select All",
                    menu_icon("wand.svg"),
                    Box::new(actions::SelectAll),
                )
                .menu_with_icon(
                    "Refresh",
                    menu_icon("refresh.svg"),
                    Box::new(actions::Refresh),
                )
                .separator()
                .menu_with_icon(
                    "Open in Terminal",
                    menu_icon("terminal.svg"),
                    Box::new(actions::OpenTerminal),
                )
                .menu_with_icon(
                    "Copy Folder Path",
                    menu_icon("copy.svg"),
                    Box::new(actions::CloseAllWindows),
                )
                .menu_with_icon(
                    "Properties",
                    menu_icon("info.svg"),
                    Box::new(actions::CloseAllWindows),
                )
            })
    }
}
