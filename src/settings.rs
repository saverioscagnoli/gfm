#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum ColorMode {
    Light,
    #[default]
    Dark,
}

#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum SortBy {
    #[default]
    Name,
}

pub struct Settings {
    pub color_mode: ColorMode,
    pub show_hidden: bool,
}

impl gpui::Global for Settings {}

impl Default for Settings {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::default(),
            show_hidden: false,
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
