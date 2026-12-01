use gpui::{Element, ParentElement, Styled, div};

use crate::FM;

impl FM {
    pub fn navbar(&self) -> impl gpui::IntoElement {
        div().w_full().h_6().child("navbar")
    }
}
