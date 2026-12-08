use crate::actions;

pub fn init(cx: &mut gpui::App) {
    cx.bind_keys([
        gpui::KeyBinding::new("ctrl-t", actions::NewTab, None),
        gpui::KeyBinding::new("ctrl-n", actions::NewWindow, None),
        gpui::KeyBinding::new("ctrl-shift-n", actions::NewFolder, None),
        gpui::KeyBinding::new("ctrl-q", actions::CloseTab, None),
        gpui::KeyBinding::new("ctrl-w", actions::CloseWindow, None),
        gpui::KeyBinding::new("ctrl-shift-w", actions::CloseAllWindows, None),
        gpui::KeyBinding::new("ctrl-x", actions::Cut, None),
        gpui::KeyBinding::new("ctrl-c", actions::Copy, None),
        gpui::KeyBinding::new("ctrl-v", actions::Paste, None),
        gpui::KeyBinding::new("f2", actions::Rename, None),
        gpui::KeyBinding::new("ctrl-a", actions::SelectAll, None),
        gpui::KeyBinding::new("ctrl-shift-i", actions::InvertSelection, None),
        gpui::KeyBinding::new("escape", actions::UnselectAll, None),
        gpui::KeyBinding::new("delete", actions::Trash, None),
        gpui::KeyBinding::new("shift-delete", actions::Delete, None),
        gpui::KeyBinding::new("ctrl-r", actions::Refresh, None),
        gpui::KeyBinding::new("ctrl-/", actions::SplitPane, None),
        gpui::KeyBinding::new("ctrl-shift-x", actions::ClosePane, None),
        gpui::KeyBinding::new("ctrl-h", actions::ShowHidden, None),
        gpui::KeyBinding::new("ctrl-j", actions::ShowThumbnails, None),
    ]);
}
