use gpui_kit::App;
use gpui_kit::ElementId;
use gpui_kit::base::Checkbox;
use gpui_kit::base::CheckboxIndicator;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::px;

use crate::assets::icon;

pub fn checkbox(id: impl Into<ElementId>, checked: bool, cx: &App) -> Checkbox {
    let theme = cx.theme();
    let bg = if checked { theme.primary } else { theme.muted };

    Checkbox::new(id)
        .checked(checked)
        .size(px(20.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius * 0.5)
        .cursor_pointer()
        .bg(bg)
        .child(
            CheckboxIndicator::new()
                .checked(checked)
                .when(checked, |el| {
                    el.child(
                        icon("check.svg")
                            .size(px(14.))
                            .text_color(theme.primary_foreground),
                    )
                }),
        )
}
