use std::fs;
use std::path::PathBuf;

use gpui_kit::Action;
use gpui_kit::ClipboardItem;
use traccia::error;
use traccia::info;
use traccia::warn;

use crate::FM;

gpui_kit::actions!(
    fm,
    [
        NewEmptyFile,
        NewFolder,
        Copy,
        Cut,
        Paste,
        Trash,
        Delete,
        Rename,
        GoUp,
        GoBack,
        GoForward,
        SelectAll,
        ToggleHiddenFiles,
        Quit,
    ]
);

#[derive(Action, Clone, PartialEq, Debug)]
#[action(namespace = fm, no_json)]
pub struct Go(pub PathBuf);

impl FM {
    pub fn on_new_empty_file(
        &mut self,
        _: &NewEmptyFile,
        _w: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) {
        fs::File::create(self.current.join(PathBuf::from("New file"))).unwrap();
    }

    pub fn on_copy(
        &mut self,
        _: &Copy,
        _w: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) {
    }

    pub fn on_cut(
        &mut self,
        _: &Cut,
        _w: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) {
    }

    pub fn on_paste(
        &mut self,
        _: &Paste,
        _w: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) {
    }

    pub fn on_trash(
        &mut self,
        _: &Trash,
        _w: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) {
        if let Err(e) = trash::delete_all(self.selected.drain()) {
            error!("{}", e);
        }
    }

    pub fn on_go_up(
        &mut self,
        _: &GoUp,
        win: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        let current = self.current.clone();
        if let Some(parent) = current.parent() {
            if let Err(e) = self.navigate(&parent, win, cx) {
                error!("{}", e);
            }
        } else {
            warn!("there is no parent folder");
        }
    }

    pub fn on_go(
        &mut self,
        action: &Go,
        win: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        let path = &action.0;

        if let Err(e) = self.navigate(path, win, cx) {
            error!("{}", e)
        }
    }

    pub fn on_select_all(
        &mut self,
        _: &SelectAll,
        _w: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        self.selected.clear();
        self.selected.extend(
            self.entries
                .iter()
                .map(|e| e.path().to_path_buf())
                .collect::<Vec<_>>(),
        );
        cx.notify();

        info!("selecting all elements");
    }

    pub fn on_toggle_hidden_files(
        &mut self,
        _: &ToggleHiddenFiles,
        _w: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        self.settings.show_hidden = !self.settings.show_hidden;
        cx.notify();

        info!("set 'show hidden files' to {}", self.settings.show_hidden);
    }

    pub fn on_quit(
        &mut self,
        _: &Quit,
        _w: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) {
        cx.quit();
    }
}
