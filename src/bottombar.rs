use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder;

use crate::FM;

impl FM {
    pub fn bottombar(&self, item_count: usize) -> impl gpui_kit::IntoElement {
        div()
            .w_full()
            .h_6()
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .text_xs()
            .child(format!("{} items", item_count))
            .when(self.selected.len() >= 1, |el| {
                el.child(format!("{} selected", self.selected.len()))
            })
    }
}
