use std::path::Path;

use gpui_kit::{
    InteractiveElement, ParentElement, Role::Button, StatefulInteractiveElement, Styled,
    component::input::Input, div, px, rgb,
};
use traccia::error;

use crate::{FM, assets::icon};

impl FM {
    pub fn navbar(&self, cx: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        div()
            .w_full()
            .h_12()
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .child(
                div()
                    .id("go-up")
                    .size_8()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x252525)))
                    .active(|s| s.bg(rgb(0x363636)))
                    .on_click(cx.listener(|this, _, win, cx| {
                        if let Some(parent) = this.current.parent().map(Path::to_path_buf)
                            && let Err(e) = this.navigate(parent, win, cx)
                        {
                            error!("{}", e);
                        }
                    }))
                    .child(icon("arrowup.svg").size(px(18.))),
            )
            .child(
                div()
                    .id("go-left")
                    .size_8()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x252525)))
                    .active(|s| s.bg(rgb(0x363636)))
                    .child(icon("arrowleft.svg").size(px(18.))),
            )
            .child(
                div()
                    .id("go-right")
                    .size_8()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x252525)))
                    .active(|s| s.bg(rgb(0x363636)))
                    .child(icon("arrowright.svg").size(px(18.))),
            )
            .child(
                div()
                    .id("refresh")
                    .size_8()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x252525)))
                    .active(|s| s.bg(rgb(0x363636)))
                    .on_click(cx.listener(|this, _, win, cx| {
                        let current = this.current.clone();

                        if let Err(e) = this.navigate(&current, win, cx) {
                            error!("{}", e);
                        }
                    }))
                    .child(icon("refresh.svg").size(px(18.))),
            )
            .child(Input::new(&self.address).flex_1())
            .child(
                div()
                    .id("local-search")
                    .size_8()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x252525)))
                    .active(|s| s.bg(rgb(0x363636)))
                    .child(icon("search-local.svg").size(px(18.))),
            )
            .child(
                div()
                    .id("global-search")
                    .size_8()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x252525)))
                    .active(|s| s.bg(rgb(0x363636)))
                    .child(icon("search.svg").size(px(18.))),
            )
    }
}
