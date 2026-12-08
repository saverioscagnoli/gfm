use traccia::info;
use traccia::warn;

use crate::FM;
use crate::settings::Settings;

gpui::actions!(
    fm,
    [
        NewTab,
        NewWindow,
        NewFolder,
        NewFile,
        CloseTab,
        CloseWindow,
        CloseAllWindows,
        Cut,
        Copy,
        Paste,
        Rename,
        SelectAll,
        InvertSelection,
        UnselectAll,
        Trash,
        Delete,
        Refresh,
        SplitPane,
        ClosePane,
        ShowHidden,
        ShowThumbnails,
        SetFoldersFirst,
        SetHiddenFirst,
        SetCaseSensitive,
    ]
);

impl FM {
    pub fn on_new_tab(
        &mut self,
        _: &NewTab,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_new_window(
        &mut self,
        _: &NewWindow,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_new_folder(
        &mut self,
        _: &NewFolder,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_new_file(
        &mut self,
        _: &NewFile,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_close_tab(
        &mut self,
        _: &CloseTab,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_close_window(
        &mut self,
        _: &CloseWindow,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_close_all_windows(
        &mut self,
        _: &CloseAllWindows,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_cut(&mut self, _: &Cut, _win: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}
    pub fn on_copy(&mut self, _: &Copy, _win: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}
    pub fn on_paste(&mut self, _: &Paste, _win: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}

    pub fn on_rename(
        &mut self,
        _: &Rename,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_select_all(
        &mut self,
        _: &SelectAll,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.active_browser.update(cx, |browser, cx| {
            browser.select_all(cx);
        });
    }

    pub fn on_invert_selection(
        &mut self,
        _: &InvertSelection,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_unselect_all(
        &mut self,
        _: &UnselectAll,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_trash(&mut self, _: &Trash, _win: &mut gpui::Window, _cx: &mut gpui::Context<Self>) {}

    pub fn on_delete(
        &mut self,
        _: &Delete,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_refresh(
        &mut self,
        _: &Refresh,
        _win: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) {
    }

    pub fn on_split_pane(
        &mut self,
        _: &SplitPane,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let pane = Self::new_browser_pane(win, cx);

        self.active_browser = gpui::Entity::clone(&pane.browser);
        self.panes.push(pane);

        let focus_handle = self.active_browser.read(cx).focus_handle().clone();
        focus_handle.focus(win, cx);

        cx.notify();
        info!("split pane");
    }

    pub fn on_close_pane(
        &mut self,
        _: &ClosePane,
        win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if self.panes.len() == 1 {
            warn!("cannot when there's only one pane");
            return;
        }

        let focused_index = self.panes.iter().position(|pane| {
            pane.browser
                .read(cx)
                .focus_handle()
                .contains_focused(win, cx)
        });

        if let Some(index) = focused_index {
            let closed = self.panes.remove(index);

            if closed.browser == self.active_browser {
                let next_index = index.min(self.panes.len() - 1);
                self.active_browser = gpui::Entity::clone(&self.panes[next_index].browser);

                let focus_handle = self.active_browser.read(cx).focus_handle().clone();
                focus_handle.focus(win, cx);
            }

            cx.notify();
            info!("closed active pane");
        }
    }

    pub fn on_show_hidden(
        &mut self,
        _: &ShowHidden,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.show_hidden = !settings.show_hidden
    }

    pub fn on_show_thumbnails(
        &mut self,
        _: &ShowThumbnails,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.show_thumbnails = !settings.show_thumbnails
    }

    pub fn on_set_folders_first(
        &mut self,
        _: &SetFoldersFirst,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.sort.folders_first = !settings.sort.folders_first
    }

    pub fn on_set_hidden_first(
        &mut self,
        _: &SetHiddenFirst,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.sort.hidden_first = !settings.sort.hidden_first
    }

    pub fn on_set_case_sensitive(
        &mut self,
        _: &SetCaseSensitive,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let settings = cx.global_mut::<Settings>();
        settings.sort.case_sensitive = !settings.sort.case_sensitive
    }
}
