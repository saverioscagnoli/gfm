use gpui_kit::{ParentElement, Styled, div};

use crate::FM;

impl FM {
    pub fn topbar(&self) -> impl gpui_kit::IntoElement {
        div().w_full().h_6().child("topbar")
    }
}
