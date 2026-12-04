use gpui_kit as gpui;
use gpui_kit::AppContext;
use gpui_kit::Focusable;
use gpui_kit::base::Root;
use traccia::Style;
use url::Url;
use wl_clipboard_rs::copy::MimeType;
use wl_clipboard_rs::copy::Options;
use wl_clipboard_rs::copy::Source;

use std::fs;
use std::io;
use std::path::PathBuf;

use gpui::Action;
use traccia::error;
use traccia::info;
use traccia::warn;

use crate::FM;
use crate::nav;
use crate::settings::SortingBy;
use crate::settings::SortingOrder;
use crate::settings::View;
use crate::util;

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
        ToggleThumbnails,
        ToggleCheckboxes,
        ToggleFoldersFirst,
        ToggleHiddenFirst,
        ToggleCaseSensitive,
        GoUp,
        GoBack,
        GoForward,
    ]
);

#[derive(Action)]
#[derive(Debug, Clone, PartialEq, PartialOrd)]
#[action(namespace=fm, no_json)]
pub struct NewFromTemplate(pub nav::Entry);

#[derive(Action)]
#[derive(Debug, Clone, PartialEq, PartialOrd)]
#[action(namespace=fm, no_json)]
pub struct Open(pub PathBuf);

#[derive(Action)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[action(namespace = fm, no_json)]
pub struct SetSortingBy(pub SortingBy);

#[derive(Action)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[action(namespace = fm, no_json)]
pub struct SetSortingOrder(pub SortingOrder);

#[derive(Action)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[action(namespace = fm, no_json)]
pub struct SetView(pub View);

#[derive(Action)]
#[derive(Debug, Clone, PartialEq, PartialOrd)]
#[action(namespace = fm, no_json)]
pub struct Go(pub PathBuf);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SearchScope {
    Local,
    Global,
}

#[derive(Action)]
#[derive(Debug, Clone, PartialEq, PartialOrd)]
#[action(namespace=fm, no_json)]
pub struct ToggleSearch(pub SearchScope);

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

    pub fn on_new_from_template(
        &mut self,
        action: &NewFromTemplate,
        _w: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
        let name = action.0.name();
        let dest = self.current.join(name);

        if let Err(e) = fs::copy(action.0.path(), dest) {
            error!("failed to create new file from template: {}", e);
        }
    }

    pub fn on_open(&mut self, action: &Open, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {
        if let Err(e) = open::that_detached(&action.0) {
            error!("{}", e);
            return;
        }

        info!("opening {}", action.0.display());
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

    pub fn on_copy(&mut self, _: &Copy, _w: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        if self.selected.is_empty() {
            return;
        }

        let mut payload = String::from("copy");

        for path in &self.selected {
            let Ok(uri) = Url::from_file_path(path) else {
                error!("Invalid path: {}", path.display());
                return;
            };

            payload.push('\n');
            payload.push_str(uri.as_str());
        }

        match Options::new().copy(
            Source::Bytes(payload.into_bytes().into()),
            MimeType::Specific("x-special/gnome-copied-files".into()),
        ) {
            Ok(_) => info!("copied {} files to clipboard", self.selected.len()),
            Err(e) => error!("Clipboard error: {e}"),
        }
    }

    pub fn on_paste(&mut self, _: &Paste, _w: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        let current = self.current.clone();

        cx.background_executor()
            .spawn(async move {
                let paths = match util::clipboard_get_paths() {
                    Ok(p) => p,
                    Err(e) => {
                        error!("failed to paste: {}", e);
                        return;
                    }
                };

                let mut n = 0;

                for path in paths {
                    let Some(name) = path.file_name() else {
                        continue;
                    };

                    let destination = current.join(name);

                    if let Err(e) = util::copy(&path, &destination) {
                        error!("failed to paste {}: {}", path.display(), e);
                        continue;
                    }

                    n += 1;
                }

                info!("pasted {} entries into {}", n, current.display());
            })
            .detach();
    }

    pub fn on_rename(&mut self, _: &Rename, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {
        if self.selected.len() != 1 {
            warn!("cannot rename no items (or multiple (yet))");
            return;
        }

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
        cx: &mut gpui::Context<Self>,
    ) {
        for e in &self.entries {
            if self.selected.contains(e.path()) {
                self.selected.remove(e.path());
            } else {
                self.selected.insert(e.path().to_path_buf());
            }
        }

        cx.notify();
    }

    pub fn on_unselect_all(
        &mut self,
        _: &UnselectAll,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if self.selected.len() == 0 {
            warn!("cannot unselect when there is nothing selected");
            return;
        }

        let n = self.selected.len();
        self.selected.clear();
        cx.notify();

        info!("unselected {} entries", n);
    }

    pub fn on_trash(&mut self, _: &Trash, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {
        if self.selected.len() == 0 {
            warn!("there's nothing to move to trash");
            return;
        }

        match trash::delete_all(self.selected.iter()) {
            Ok(()) => self.selected.clear(),
            Err(e) => error!("{}", e),
        }
    }

    pub fn on_delete(&mut self, _: &Delete, _w: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {
        if self.selected.len() == 0 {
            warn!("there's nothing to delete");
            return;
        }
    }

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

    pub fn on_toggle_thumbnails(
        &mut self,
        _: &ToggleThumbnails,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.show_thumbnails = !self.settings.show_thumbnails;
        cx.notify();

        info!("set 'show thumbnails' to {}", self.settings.show_thumbnails);
    }

    pub fn on_toggle_checkboxes(
        &mut self,
        _: &ToggleCheckboxes,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.show_checkboxes = !self.settings.show_checkboxes;
        cx.notify();

        info!("set 'show checkboxes' to {}", self.settings.show_checkboxes);
    }

    pub fn on_set_sorting_by(
        &mut self,
        action: &SetSortingBy,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.sorting = action.0;
        win.dispatch_action(Box::new(Refresh), cx);

        info!("set sorting to be {:?}", self.settings.sorting);
    }

    pub fn on_set_sorting_order(
        &mut self,
        action: &SetSortingOrder,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.sorting_order = action.0;
        win.dispatch_action(Box::new(Refresh), cx);

        info!("set sorting order to be {:?}", self.settings.sorting_order);
    }

    pub fn on_toggle_folders_first(
        &mut self,
        _: &ToggleFoldersFirst,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.folders_first = !self.settings.folders_first;
        win.dispatch_action(Box::new(Refresh), cx);

        info!(
            "set 'show folders first' to {}",
            self.settings.folders_first
        );
    }

    pub fn on_toggle_hidden_first(
        &mut self,
        _: &ToggleHiddenFirst,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.hidden_first = !self.settings.hidden_first;
        win.dispatch_action(Box::new(Refresh), cx);
        info!("set 'show hidden first' to {}", self.settings.hidden_first);
    }

    pub fn on_toggle_case_sensitive(
        &mut self,
        _: &ToggleCaseSensitive,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.case_sensitive = !self.settings.case_sensitive;
        win.dispatch_action(Box::new(Refresh), cx);

        info!(
            "set 'case sensitive display' to {}",
            self.settings.case_sensitive
        );
    }

    pub fn on_set_view(
        &mut self,
        action: &SetView,
        _w: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.settings.view = action.0;
        cx.notify();

        info!("set view mode to {:?}", self.settings.view);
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

    pub fn on_toggle_search(
        &mut self,
        action: &ToggleSearch,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.search_scope = if self.search_scope == Some(action.0) {
            self.search.update(cx, |state, cx| {
                state.set_value("", win, cx);
            });

            self.focus.focus(win, cx);
            None
        } else {
            self.search.read(cx).focus_handle(cx).focus(win, cx);
            Some(action.0)
        };

        cx.notify();

        info!("set search scope to {:?}", self.search_scope);
    }
}
