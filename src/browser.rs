use std::ops::Range;
use std::path::Path;

use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use traccia::error;
use traccia::info;

use crate::nav;
use crate::settings::Settings;
use crate::ui;

pub struct Browser {
    req_id: u64,
    state: nav::Navigation,
    visible: Vec<usize>,
    focus_handle: gpui::FocusHandle,
    scrollbar: ui::ScrollbarList,
}

impl Browser {
    pub fn new(cx: &mut gpui::Context<Self>) -> Self {
        let mut this = Self {
            req_id: 0,
            state: nav::Navigation::default(),
            visible: Vec::new(),
            focus_handle: cx.focus_handle(),
            scrollbar: ui::ScrollbarList::default(),
        };

        let path = this.state.path.clone();

        this.load(path, cx);

        cx.observe_global::<Settings>(|this, cx| {
            this.visible = this.visible_indices(cx);
            cx.notify();
        })
        .detach();
        info!("observing settings changes in browser");

        this
    }

    pub fn focus_handle(&self) -> &gpui::FocusHandle {
        &self.focus_handle
    }

    pub fn status_text(&self) -> String {
        let path = self.state.path.display();

        if self.state.loading {
            format!("{} Loading...", path)
        } else {
            format!("{} items", self.visible.len())
        }
    }

    pub fn load<P>(&mut self, path: P, cx: &mut gpui::Context<Self>)
    where
        P: AsRef<Path>,
    {
        let path = path.as_ref();
        self.req_id += 1;

        let req_id = self.req_id;

        self.state.path = path.to_path_buf();
        self.state.entries.clear();
        self.visible.clear();
        self.state.loading = true;
        cx.notify();

        let task = nav::list_dir(&self.state.path, cx);

        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.req_id != req_id {
                    return;
                }

                this.state.loading = false;

                match res {
                    Ok(e) => {
                        this.state.entries = e;
                        this.visible = this.visible_indices(cx);
                    }
                    Err(e) => error!("failed to change navigation state: {}", e),
                }

                cx.notify();
            });
        })
        .detach();
    }

    fn visible_indices(&self, cx: &mut gpui::Context<Self>) -> Vec<usize> {
        let settings = cx.global::<Settings>();
        let entries = &self.state.entries;

        let mut visible = (0..entries.len())
            .filter(|&i| settings.show_hidden || !entries[i].is_hidden())
            .collect::<Vec<usize>>();

        visible.sort_unstable_by(|&a, &b| {
            let a = &entries[a];
            let b = &entries[b];

            let a_is_dir = matches!(a.kind, nav::EntryKind::Directory);
            let b_is_dir = matches!(b.kind, nav::EntryKind::Directory);

            b_is_dir.cmp(&a_is_dir).then_with(|| a.name.cmp(&b.name))
        });

        visible
    }

    pub fn entry(
        i: usize,
        e: &nav::Entry,
        cx: &mut gpui::Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = cx.global::<ui::Theme>();
        let path = e.path.clone();

        div()
            .id(format!("entry-{}", i))
            .w_full()
            .h(ui::BROWSER_ENTRY_HEIGHT)
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .hover(|s| s.bg(theme.secondary_hover))
            .on_click(cx.listener(move |this, _ev, _w, cx| this.load(&path, cx)))
            .child(e.icon())
            .child(e.name.clone())
    }
}

impl gpui::Render for Browser {
    fn render(
        &mut self,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();
        let row_count = self.visible.len();

        let list = gpui::uniform_list(
            "browser-entries",
            row_count,
            cx.processor(|this, range: Range<usize>, _win, cx| {
                range
                    .map(|row| {
                        let i = this.visible[row];
                        Self::entry(i, &this.state.entries[i], cx)
                    })
                    .collect()
            }),
        );

        self.scrollbar
            .wrap(
                list,
                row_count,
                ui::BROWSER_ENTRY_HEIGHT,
                theme.border_strong,
            )
            .track_focus(&self.focus_handle)
    }
}
