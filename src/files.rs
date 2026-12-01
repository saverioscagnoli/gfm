use std::ops::Range;

use gpui_kit::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb};
use traccia::error;

use crate::{FM, assets::icon, nav, ui};

impl FM {
    fn entry(&self, cx: &mut gpui_kit::Context<Self>, en: &nav::Entry) -> gpui_kit::Stateful<gpui_kit::Div> {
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
            .child(ui::checkbox(
                format!("e-checkbox-{}", en.path().display()),
                true,
            ))
            .child(icon(en.kind().icon()).size(px(32.)))
            .child(en.name().to_owned())
    }

    pub fn files(&self, cx: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        gpui_kit::uniform_list(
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
