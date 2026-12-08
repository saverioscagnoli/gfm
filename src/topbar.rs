use std::collections::HashSet;
use std::path::PathBuf;

use gpui::ParentElement;
use gpui::Styled;
use gpui::div;

use crate::actions;
use crate::assets::Icon;
use crate::browser::Browser;
use crate::dev;
use crate::settings::ColorMode;
use crate::settings::Settings;
use crate::settings::SortBy;
use crate::settings::SortOrder;
use crate::settings::ViewMode;
use crate::ui;

#[derive(gpui::IntoElement)]
pub struct Topbar {
    app_focus_handle: gpui::FocusHandle,
    browser: gpui::Entity<Browser>,
    places: gpui::Entity<Vec<(PathBuf, Icon)>>,
    devices: gpui::Entity<dev::Devices>,
    templates: gpui::Entity<HashSet<PathBuf>>,
}

impl Topbar {
    pub fn new(
        app_focus_handle: &gpui::FocusHandle,
        browser: &gpui::Entity<Browser>,
        places: &gpui::Entity<Vec<(PathBuf, Icon)>>,
        devices: &gpui::Entity<dev::Devices>,
        templates: &gpui::Entity<HashSet<PathBuf>>,
    ) -> Self {
        Self {
            app_focus_handle: app_focus_handle.clone(),
            browser: gpui::Entity::clone(browser),
            places: gpui::Entity::clone(places),
            devices: gpui::Entity::clone(devices),
            templates: gpui::Entity::clone(templates),
        }
    }
}

impl gpui::RenderOnce for Topbar {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();
        let settings = cx.global::<Settings>();
        let browser = self.browser.read(cx);
        let selected = browser.selected.len();

        // Copiable values, so that i dont have to clone everything
        let show_hidden = settings.show_hidden;
        let show_thumbs = settings.show_thumbnails;
        let color_mode = settings.color_mode;
        let view_mode = settings.view;
        let sort = settings.sort;

        div()
            .w_full()
            .h(ui::TOPBAR_HEIGHT)
            .flex()
            .items_center()
            .px_2()
            .bg(theme.surface)
            .child(
                ui::MenuBar::new("menubar")
                    .action_target(&self.app_focus_handle)
                    .menu(
                        "File",
                        ui::Menu::new()
                            .item("grid-2x2-plus", "New Tab", actions::NewTab)
                            .item("window-plus", "New Window", actions::NewWindow)
                            .separator()
                            .item("folder-pen", "New Folder", actions::NewFolder)
                            .submenu(
                                "file-pen",
                                "New File",
                                ui::Menu::new()
                                    .item("file", "New File", actions::NewFile)
                                    .separator()
                                    .section_title("Templates")
                                    .items(self.templates.read(cx).iter().map(|p| {
                                        (
                                            "file",
                                            p.file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| String::from("?")),
                                            actions::NewFile,
                                        )
                                    })),
                            )
                            .separator()
                            .item("grid-2x2-x", "Close Tab", actions::CloseTab)
                            .item("window-x", "Close Window", actions::CloseWindow)
                            .danger()
                            .item("log-out", "Close All Windows", actions::CloseAllWindows)
                            .danger(),
                    )
                    .menu(
                        "Edit",
                        ui::Menu::new()
                            .item("scissors", "Cut", actions::Cut)
                            .disabled(selected == 0)
                            .item("copy", "Copy", actions::Copy)
                            .disabled(selected == 0)
                            .item("paste", "Paste", actions::Paste)
                            .item("pencil-line", "Rename", actions::Refresh)
                            .disabled(selected != 1)
                            .separator()
                            .item("wand", "Select All Entries", actions::SelectAll)
                            .item(
                                "squares-exclude",
                                "Invert Selection",
                                actions::InvertSelection,
                            )
                            .item("square-dashed-x", "Unselect All", actions::UnselectAll)
                            .disabled(selected == 0)
                            .separator()
                            .item("trash", "Move to Trash", actions::Trash)
                            .danger()
                            .disabled(selected == 0)
                            .item("delete", "Delete", actions::Delete)
                            .danger()
                            .disabled(selected == 0),
                    )
                    .menu(
                        "View",
                        ui::Menu::new()
                            .item("refresh", "Refresh", actions::Refresh)
                            .separator()
                            .check_item(show_hidden, "Show Hidden", actions::ShowHidden)
                            .check_item(show_thumbs, "Show Thumbnails", actions::ShowThumbnails)
                            .separator()
                            .item("square-axis-vertical", "Split Pane", actions::SplitPane)
                            .item("square", "Close Pane", actions::ClosePane)
                            .disabled(false)
                            .submenu(
                                "view",
                                "View",
                                ui::Menu::new()
                                    .section_title("Mode")
                                    .radio_item(
                                        view_mode == ViewMode::List,
                                        "List",
                                        actions::SetViewMode(ViewMode::List),
                                    )
                                    .radio_item(
                                        view_mode == ViewMode::Compact,
                                        "Compact",
                                        actions::SetViewMode(ViewMode::Compact),
                                    )
                                    .separator()
                                    .section_title("Color Mode")
                                    .radio_item(
                                        color_mode == ColorMode::Light,
                                        "Light",
                                        actions::SetColorMode(ColorMode::Light),
                                    )
                                    .radio_item(
                                        color_mode == ColorMode::Dark,
                                        "Dark",
                                        actions::SetColorMode(ColorMode::Dark),
                                    ),
                            )
                            .submenu(
                                "arrow-down-up",
                                "Sorting",
                                ui::Menu::new()
                                    .radio_item(
                                        sort.by == SortBy::Name,
                                        "By Name",
                                        actions::SetSortBy(SortBy::Name),
                                    )
                                    .radio_item(
                                        sort.by == SortBy::Size,
                                        "By Size",
                                        actions::SetSortBy(SortBy::Size),
                                    )
                                    .radio_item(
                                        sort.by == SortBy::Type,
                                        "By Type",
                                        actions::SetSortBy(SortBy::Type),
                                    )
                                    .radio_item(
                                        sort.by == SortBy::ModificationDate,
                                        "By Modification Date",
                                        actions::SetSortBy(SortBy::ModificationDate),
                                    )
                                    .radio_item(
                                        sort.by == SortBy::CreationDate,
                                        "By Creation Date",
                                        actions::SetSortBy(SortBy::CreationDate),
                                    )
                                    .separator()
                                    .radio_item(
                                        sort.order == SortOrder::Ascending,
                                        "Ascending",
                                        actions::SetSortOrder(SortOrder::Ascending),
                                    )
                                    .radio_item(
                                        sort.order == SortOrder::Descending,
                                        "Descending",
                                        actions::SetSortOrder(SortOrder::Descending),
                                    )
                                    .separator()
                                    .check_item(
                                        sort.folders_first,
                                        "Folders First",
                                        actions::SetFoldersFirst,
                                    )
                                    .check_item(
                                        sort.hidden_first,
                                        "Hidden First",
                                        actions::SetHiddenFirst,
                                    )
                                    .check_item(
                                        sort.case_sensitive,
                                        "Case Sensitive",
                                        actions::SetCaseSensitive,
                                    ),
                            ),
                    )
                    .menu(
                        "Go",
                        ui::Menu::new()
                            .section_title("Places")
                            .items(self.places.read(cx).iter().map(|(path, icon)| {
                                (
                                    icon.name(),
                                    path.file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_else(|| String::from("?")),
                                    actions::Go(path.clone()),
                                )
                            }))
                            .separator()
                            .section_title("Devices")
                            .items(
                                self.devices
                                    .read(cx)
                                    .iter()
                                    .filter(|d| {
                                        d.visible() && d.is_mounted() && d.mount_point().is_some()
                                    })
                                    .map(|d| {
                                        (
                                            d.icon().name(),
                                            d.name(),
                                            actions::Go(
                                                d.mount_point().map(|p| p.to_path_buf()).unwrap(),
                                            ),
                                        )
                                    }),
                            ),
                    )
                    .menu(
                        "Help",
                        ui::Menu::new().item("info", "About", actions::SetFoldersFirst),
                    ),
            )
    }
}
