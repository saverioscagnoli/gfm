use crate::actions;

pub fn init(cx: &mut gpui::App) {
    cx.bind_keys([
        gpui::KeyBinding::new("f3", actions::SplitPane, None),
        gpui::KeyBinding::new("ctrl-h", actions::ToggleShowHidden, None),
        gpui::KeyBinding::new("ctrl-shift-t", actions::ToggleTheme, None),
    ]);
}
