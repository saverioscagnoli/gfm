use gpui_kit::{self as gpui};

use crate::actions::SearchScope;
use crate::actions::{self};

pub const CONTEXT: &str = "file-manager";

pub fn init(cx: &mut gpui::App) {
    cx.bind_keys([
        gpui::KeyBinding::new("ctrl-t", actions::NewTab, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-n", actions::NewWindow, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-shift-n", actions::NewFolder, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-q", actions::CloseTab, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-w", actions::CloseWindow, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-shift-w", actions::CloseAllWindows, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-x", actions::Cut, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-c", actions::Copy, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-v", actions::Paste, Some(CONTEXT)),
        gpui::KeyBinding::new("f2", actions::Rename, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-a", actions::SelectAll, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-shift-i", actions::InvertSelection, Some(CONTEXT)),
        gpui::KeyBinding::new("escape", actions::UnselectAll, Some(CONTEXT)),
        gpui::KeyBinding::new("delete", actions::Trash, Some(CONTEXT)),
        gpui::KeyBinding::new("shift-delete", actions::Delete, Some(CONTEXT)),
        gpui::KeyBinding::new("f5", actions::Refresh, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-r", actions::Refresh, Some(CONTEXT)),
        gpui::KeyBinding::new("ctrl-h", actions::ToggleHiddenFiles, Some(CONTEXT)),
        gpui::KeyBinding::new(
            "ctrl-f",
            actions::ToggleSearch(SearchScope::Local),
            Some(CONTEXT),
        ),
        gpui::KeyBinding::new(
            "ctrl-shift-f",
            actions::ToggleSearch(SearchScope::Global),
            Some(CONTEXT),
        ),
    ]);
}
