#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum ColorMode {
    Light,
    #[default]
    Dark,
}

#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum ViewMode {
    #[default]
    List,
    Compact,
}

#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum SortBy {
    #[default]
    Name,
    Size,
    Type,
    ModificationDate,
    CreationDate,
}

#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum SortOrder {
    #[default]
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy)]
pub struct SortSettings {
    pub by: SortBy,
    pub order: SortOrder,
    pub folders_first: bool,
    pub hidden_first: bool,
    pub case_sensitive: bool,
}

impl Default for SortSettings {
    fn default() -> Self {
        Self {
            by: SortBy::default(),
            order: SortOrder::default(),
            folders_first: true,
            hidden_first: true,
            case_sensitive: false,
        }
    }
}

pub struct Settings {
    pub color_mode: ColorMode,
    pub show_hidden: bool,
    pub show_thumbnails: bool,
    pub view: ViewMode,
    pub sort: SortSettings,
}

impl gpui::Global for Settings {}

impl Default for Settings {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::default(),
            show_hidden: false,
            show_thumbnails: true,
            view: ViewMode::default(),
            sort: SortSettings::default(),
        }
    }
}

impl Settings {
    pub fn apply(self, cx: &mut gpui::App) {
        cx.set_global(self);
    }
}

pub fn init(cx: &mut gpui::App) {
    Settings::default().apply(cx);
}
