use gpui_kit::{ParentElement, Styled, div};

use crate::FM;

impl FM {
    pub fn bottombar(&self) -> impl gpui_kit::IntoElement {
        div()
            .w_full()
            .h_6()
            .px_4()
            .text_xs()
            .child(format!("{} items", self.entries.len()))
    }
}
