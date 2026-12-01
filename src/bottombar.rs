use gpui::{ParentElement, Styled, div};

use crate::FM;

impl FM {
    pub fn bottombar(&self) -> impl gpui::IntoElement {
        div().w_full().h_6().child("bottombar")
    }
}
