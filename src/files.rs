use std::ops::Range;

use gpui::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, rgb};
use traccia::error;

use crate::{FM, assets::icon, nav};

impl FM {
    fn entry(&self, cx: &mut gpui::Context<Self>, en: &nav::Entry) -> gpui::Stateful<gpui::Div> {
        let path = en.path().to_path_buf();

        div()
            .id(format!("e-{}", en.path().display()))
            .w_full()
            .h_12()
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .hover(|style| style.bg(rgb(0x252525)))
            .on_click(cx.listener(move |this, _ev, _win, cx| {
                if let Err(e) = this.navigate(&path, cx) {
                    error!("{}", e);
                }
            }))
            .child(icon(en.kind().icon()))
            .child(en.name().to_owned())
    }

    pub fn files(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        gpui::uniform_list(
            "files",
            self.entries.len(),
            cx.processor(|this, range: Range<usize>, _window, cx| {
                range
                    .map(|i| this.entry(cx, &this.entries[i]))
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1()
        .min_w_0()
        .min_h_0()
    }
}
