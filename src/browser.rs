use std::cell::RefCell;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use traccia::error;

use crate::nav;
use crate::ui;

pub struct Browser {
    req_id: u64,
    state: nav::Navigation,
    scrollbar: ui::ScrollbarList,
}

impl Browser {
    pub fn new(cx: &mut gpui::Context<Self>) -> Self {
        let mut this = Self {
            req_id: 0,
            state: nav::Navigation::default(),
            scrollbar: ui::ScrollbarList::default(),
        };

        let path = this.state.path.clone();

        this.load(path, cx);
        this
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
                    Ok(e) => this.state.entries = e,
                    Err(e) => error!("failed to change navigation state: {}", e),
                }

                cx.notify();
            });
        })
        .detach();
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
            .px_4()
            .hover(|s| s.bg(theme.secondary_hover))
            .on_click(cx.listener(move |this, _ev, _w, cx| this.load(&path, cx)))
            .child(e.name.clone())
    }
}

impl gpui::Render for Browser {
    fn render(
        &mut self,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let row_count = self.state.entries.len();

        let list = gpui::uniform_list(
            "browser-entries",
            row_count,
            cx.processor(|this, range: Range<usize>, _win, cx| {
                range
                    .map(|i| Self::entry(i, &this.state.entries[i], cx))
                    .collect::<Vec<_>>()
            }),
        );

        self.scrollbar.wrap(
            list,
            row_count,
            ui::BROWSER_ENTRY_HEIGHT,
            cx.global::<ui::Theme>().border_strong,
        )
    }
}
