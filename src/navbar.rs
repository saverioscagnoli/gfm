use std::path::Path;
use std::time::Duration;

use gpui_kit::InteractiveElement;
use gpui_kit::ParentElement;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::div;
use gpui_kit::px;
use gpui_kit::rgb;
use traccia::error;

use crate::FM;
use crate::actions;
use crate::actions::SearchScope;
use crate::assets::icon;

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
                    .on_click(cx.listener(|_, _, win, cx| {
                        win.dispatch_action(Box::new(actions::GoUp), cx);
                    }))
                    .tooltip(|window, cx| Tooltip::new("Go to parent directory").build(window, cx))
                    .tooltip_show_delay(Duration::ZERO)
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
                    .tooltip(|window, cx| Tooltip::new("Go back").build(window, cx))
                    .tooltip_show_delay(Duration::ZERO)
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
                    .tooltip(|window, cx| Tooltip::new("Go forward").build(window, cx))
                    .tooltip_show_delay(Duration::ZERO)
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
                        win.dispatch_action(Box::new(actions::Go(this.current.clone())), cx)
                    }))
                    .tooltip(|window, cx| Tooltip::new("Refresh").build(window, cx))
                    .tooltip_show_delay(Duration::ZERO)
                    .child(icon("refresh.svg").size(px(18.))),
            )
            .child(
                Input::new(if self.search_scope.is_some() {
                    &self.search
                } else {
                    &self.address
                })
                .flex_1(),
            )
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
                    .tooltip(|window, cx| Tooltip::new("Search current folder").build(window, cx))
                    .tooltip_show_delay(Duration::ZERO)
                    .on_click(cx.listener(|_, _, win, cx| {
                        win.dispatch_action(
                            Box::new(actions::ToggleSearch(SearchScope::Local)),
                            cx,
                        );
                    }))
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
                    .tooltip(|window, cx| Tooltip::new("Search all files").build(window, cx))
                    .tooltip_show_delay(Duration::ZERO)
                    .on_click(cx.listener(|_, _, win, cx| {
                        win.dispatch_action(
                            Box::new(actions::ToggleSearch(SearchScope::Global)),
                            cx,
                        );
                    }))
                    .child(icon("search.svg").size(px(18.))),
            )
    }
}
