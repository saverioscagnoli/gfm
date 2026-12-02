use traccia::info;

use crate::FM;

gpui_kit::actions!(
    fm,
    [
        NewFolder,
        Copy,
        Cut,
        Paste,
        Delete,
        Rename,
        Refresh,
        GoUp,
        GoBack,
        GoForward,
        SelectAll,
        ToggleHiddenFiles,
        Quit,
    ]
);

impl FM {
    pub fn on_cut(
        &mut self,
        _: &Cut,
        _w: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) {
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
