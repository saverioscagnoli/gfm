use crate::actions;

pub const CONTEXT: &str = "file-manager";

pub fn init(cx: &mut gpui_kit::App) {
    cx.bind_keys([
        gpui_kit::KeyBinding::new("ctrl-x", actions::Cut, Some(CONTEXT)),
        gpui_kit::KeyBinding::new("ctrl-a", actions::SelectAll, Some(CONTEXT)),
        gpui_kit::KeyBinding::new("ctrl-h", actions::ToggleHiddenFiles, Some(CONTEXT)),
    ]);
}
