use gpui_kit as gpui;
use gpui_kit::AppContext;
use gpui_kit::base::Root;

use std::fs;
use std::path::PathBuf;

use gpui::Action;
use traccia::error;
use traccia::info;
use traccia::warn;

use crate::FM;

gpui::actions!(
    fm,
    [
        NewTab,
        NewWindow,
        NewFolder,
        NewEmptyFile,
        OpenTerminal,
        CloseTab,
        CloseWindow,
        CloseAllWindows,
        Copy,
        Cut,
        Paste,
        Trash,
        Delete,
        Rename,
        SelectAll,
        InvertSelection,
        UnselectAll,
        Refresh,
        ToggleHiddenFiles,
        GoUp,
        GoBack,
        GoForward,
    ]
);

#[derive(Action, Clone, PartialEq, Debug)]
#[action(namespace = fm, no_json)]
pub struct Go(pub PathBuf);

impl FM {
    pub fn on_new_tab(&mut self, _: &NewTab, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {
        info!("creating a new tab");
    }

    pub fn on_new_window(
        &mut self,
        _: &NewWindow,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        cx.open_window(gpui::WindowOptions::default(), |window, cx| {
            let view = cx.new(|cx| FM::new(window, cx).unwrap());

            cx.new(|cx| Root::new(view, window, cx))
        })
        .expect("Failed to open new window");
        info!("creating a new window");
    }

    pub fn on_new_folder(
        &mut self,
        _: &NewFolder,
        _w: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
        info!("creating folder");
    }

    pub fn on_new_empty_file(
        &mut self,
        _: &NewEmptyFile,
        _w: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
        fs::File::create(self.current.join(PathBuf::from("New file"))).unwrap();
        info!("created new file")
    }

    pub fn on_open_terminal(
        &mut self,
        _: &OpenTerminal,
        _w: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
        info!("opening terminal here");
    }

    pub fn on_close_tab(
        &mut self,
        _: &CloseTab,
        _w: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
        info!("closing tab");
    }

    pub fn on_close_window(
        &mut self,
        _: &CloseWindow,
        win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
        win.remove_window();
        info!("closing window");
    }

    pub fn on_close_all_windows(
        &mut self,
        _: &CloseAllWindows,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        cx.quit();
        info!("closing all windows")
    }

    pub fn on_cut(&mut self, _: &Cut, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}

    pub fn on_copy(&mut self, _: &Copy, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}

    pub fn on_paste(&mut self, _: &Paste, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}

    pub fn on_rename(&mut self, _: &Rename, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {
        info!("renaming");
    }

    pub fn on_select_all(
        &mut self,
        _: &SelectAll,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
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

    pub fn on_invert_selection(
        &mut self,
        _: &InvertSelection,
        _w: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_unselect_all(
        &mut self,
        _: &UnselectAll,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let n = self.selected.len();
        self.selected.clear();
        cx.notify();

        info!("unselected {} entries", n);
    }

    pub fn on_trash(&mut self, _: &Trash, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {
        match trash::delete_all(self.selected.iter()) {
            Ok(()) => self.selected.clear(),
            Err(e) => error!("{}", e),
        }
    }

    pub fn on_delete(&mut self, _: &Delete, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}

    pub fn on_refresh(
        &mut self,
        _: &Refresh,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let current = self.current.clone();
        if let Err(e) = self.navigate(&current, win, cx) {
            error!("failed to refresh: {}", e);
        }
    }

    pub fn on_toggle_hidden_files(
        &mut self,
        _: &ToggleHiddenFiles,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.show_hidden = !self.settings.show_hidden;
        cx.notify();

        info!("set 'show hidden files' to {}", self.settings.show_hidden);
    }

    pub fn on_go(&mut self, action: &Go, win: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        let path = &action.0;

        if let Err(e) = self.navigate(path, win, cx) {
            error!("{}", e)
        }
    }

    pub fn on_go_up(&mut self, _: &GoUp, win: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        let current = self.current.clone();
        if let Some(parent) = current.parent() {
            if let Err(e) = self.navigate(&parent, win, cx) {
                error!("{}", e);
            }
        } else {
            warn!("there is no parent folder");
        }
    }
}
