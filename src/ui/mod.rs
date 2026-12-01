use gpui::{Styled, div, px, rgb};

pub fn h_separator() -> impl gpui::IntoElement {
    div().w_full().h(px(1.)).flex_shrink_0().bg(rgb(0x363636))
}

pub fn v_separator() -> impl gpui::IntoElement {
    div().w(px(1.)).h_full().flex_shrink_0().bg(rgb(0x363636))
}
