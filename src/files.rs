use std::ops::Range;

use gpui_kit::{
    InteractiveElement, ParentElement, StatefulInteractiveElement, Styled,
    base::CheckboxState,
    component::{Sizable, Size, checkbox::Checkbox, scroll::ScrollableElement},
    div,
    prelude::FluentBuilder,
    px, rgb,
};
use traccia::error;

use crate::{FM, assets::icon, nav, ui};

impl FM {
    fn entry(
        &self,
        cx: &mut gpui_kit::Context<Self>,
        en: &nav::Entry,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let path = en.path().to_path_buf();
        let is_dir = en.is_dir();
        let selected = self.selected.contains(en.path());

        div()
            .id(format!("e-{}", en.path().display()))
            .w_full()
            .h_12()
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .hover(|style| {
                if !selected {
                    style.bg(rgb(0x252525))
                } else {
                    style
                }
            })
            .when(selected, |el| el.bg(rgb(0x363636)))
            .on_click(
                cx.listener(move |this, ev: &gpui_kit::ClickEvent, win, cx| {
                    if ev.click_count() == 2 && is_dir {
                        if let Err(e) = this.navigate(&path, win, cx) {
                            error!("{}", e);
                        }
                    } else if ev.click_count() == 1 {
                        this.selected.clear();
                        this.selected.insert(path.clone());
                    }
                }),
            )
            .child(
                ui::checkbox(format!("e-checkbox-{}", en.path().display()), selected, cx)
                    .on_change({
                        let path = en.path().to_path_buf();
                        let entity = cx.entity().downgrade();

                        move |state, _, _, cx| {
                            cx.stop_propagation();

                            let _ = entity.update(cx, |this, cx| {
                                if state == CheckboxState::Checked {
                                    this.selected.insert(path.clone());
                                } else {
                                    this.selected.remove(&path);
                                }

                                cx.notify();
                            });
                        }
                    }),
            )
            .child(icon(en.kind().icon()).size(px(32.)))
            .child(en.name().to_owned())
    }

    pub fn files(&self, cx: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(
                gpui_kit::uniform_list(
                    "files",
                    self.entries.len(),
                    cx.processor(|this, range: Range<usize>, _window, cx| {
                        range
                            .map(|i| this.entry(cx, &this.entries[i]))
                            .collect::<Vec<_>>()
                    }),
                )
                .track_scroll(&self.files_scroll)
                .size_full(),
            )
            .vertical_scrollbar(&self.files_scroll)
    }
}
