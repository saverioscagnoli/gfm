mod checkbox;

use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;
use gpui_kit::rgb;

pub use checkbox::*;

pub fn h_separator() -> impl gpui_kit::IntoElement {
    div().w_full().h(px(1.)).flex_shrink_0().bg(rgb(0x363636))
}

pub fn v_separator() -> impl gpui_kit::IntoElement {
    div().w(px(1.)).h_full().flex_shrink_0().bg(rgb(0x363636))
}
