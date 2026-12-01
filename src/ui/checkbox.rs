use crate::assets::icon;
use gpui_kit::{Div, ElementId, Stateful, div, prelude::*, px, rgb};

pub fn checkbox(id: impl Into<ElementId>, checked: bool) -> Stateful<Div> {
    div()
        .id(id)
        .size_4()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_sm()
        .cursor_pointer()
        .border_1()
        .border_color(rgb(0x606060))
        .hover(|s| s.border_color(rgb(0x909090)))
        .when(checked, |el| {
            el.bg(rgb(0x4080df))
                .border_color(rgb(0x4080df))
                .child(icon("check.svg").size(px(12.)))
        })
}
