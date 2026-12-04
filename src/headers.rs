use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;
use gpui_kit::{self as gpui};

use crate::FM;

pub const SIZE_WIDTH: f32 = 100.;
pub const TYPE_WIDTH: f32 = 140.;
pub const MODIFIED_WIDTH: f32 = 180.;

impl FM {
    pub fn headers(&self) -> impl gpui::IntoElement {
        div()
            .w_full()
            .h_8()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap_4()
            .px_4()
            .child(div().flex_1().min_w_0().child("Name"))
            .child(div().w(px(SIZE_WIDTH)).flex_shrink_0().child("Size"))
            .child(div().w(px(TYPE_WIDTH)).flex_shrink_0().child("Type"))
            .child(
                div()
                    .w(px(MODIFIED_WIDTH))
                    .flex_shrink_0()
                    .child("Modified"),
            )
    }
}
