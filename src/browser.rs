use std::ops::Range;
use std::path::Path;

use gpui::ParentElement;
use gpui::Styled;
use gpui::div;
use traccia::error;

use crate::nav;
use crate::ui;

pub struct Browser {
    req_id: u64,
    state: nav::Navigation,
}

impl Browser {
    pub fn new(cx: &mut gpui::Context<Self>) -> Self {
        let mut this = Self {
            req_id: 0,
            state: nav::Navigation::default(),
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
}

impl gpui::Render for Browser {
    fn render(
        &mut self,
        _win: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let list = gpui::uniform_list(
            "browser-entries",
            self.state.entries.len(),
            cx.processor(|this, range: Range<usize>, _win, cx| {
                range
                    .map(|i| {
                        let path = &this.state.entries[i];
                        let name = path.file_name().unwrap_or(path.as_os_str());
                        let label = name.to_string_lossy().into_owned();
                        let path = path.clone();

                        let button = ui::Button::new(format!("entry-{}", i))
                            .label(label)
                            .on_click(cx.listener(move |this, _ev, _w, cx| {
                                this.load(&path, cx);
                            }));

                        div().w_full().h(ui::BROWSER_ENTRY_HEIGHT).child(button)
                    })
                    .collect::<Vec<_>>()
            }),
        );

        div()
            .flex_1()
            .h_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(list.size_full())
    }
}
