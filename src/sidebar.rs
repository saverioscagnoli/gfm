use std::path::Path;

use gpui_kit::InteractiveElement;
use gpui_kit::ParentElement;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::px;
use gpui_kit::rgb;
use traccia::error;

use crate::FM;
use crate::assets::icon;
use crate::nav;
use crate::util;

fn sidebar_item<P>(
    cx: &mut gpui_kit::Context<FM>,
    path: P,
    ic: &'static str,
) -> gpui_kit::Stateful<gpui_kit::Div>
where
    P: AsRef<Path>,
{
    let path = path.as_ref().to_path_buf();
    let name = if Some(&path) == dirs::home_dir().as_ref() {
        String::from("Home")
    } else if Some(&path) == dirs::data_dir().map(|p| p.join("Trash/files")).as_ref() {
        String::from("Trash")
    } else {
        path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| String::from("?"))
    };

    let id = gpui_kit::SharedString::from(path.to_string_lossy().into_owned());

    div()
        .id(id)
        .h_10()
        .flex()
        .items_center()
        .gap_2()
        .px_4()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0x252525)))
        .active(|style| style.bg(rgb(0x363636)))
        .on_click(cx.listener(move |this, _, win, cx| {
            if let Err(e) = this.navigate(&path, win, cx) {
                error!("{}", e);
            }
        }))
        .child(icon(ic))
        .child(name)
}

fn device_item(
    cx: &mut gpui_kit::Context<FM>,
    device: &nav::Device,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let name = device.name();
    let ic = device.icon();
    let id = gpui_kit::SharedString::from(device.id.clone());
    let show_eject = device.is_mounted() && device.ejectable;
    let device = device.clone();
    let usage = device.display_usage();

    div()
        .id(id)
        .flex()
        .flex_col()
        .gap_2()
        .px_4()
        .py_2()
        .rounded_md()
        .hover(|style| style.bg(rgb(0x252525)))
        .active(|style| style.bg(rgb(0x363636)))
        .on_click(cx.listener(move |this, _, win, cx| {
            this.open_device(device.clone(), win, cx);
        }))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .child(div().flex().gap_2().child(icon(ic)).child(name))
                .when(show_eject, |el| el.child(icon("eject.svg"))),
        )
        .when_some(usage, |el, usage| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        Progress::new("disk-usage")
                            .value(usage.percentage())
                            .w_full(),
                    )
                    .child(div().text_xs().child(format!(
                        "{} free of {}",
                        util::format_size(usage.available),
                        util::format_size(usage.total),
                    ))),
            )
        })
}

impl FM {
    fn places(&self, cx: &mut gpui_kit::Context<FM>) -> impl gpui_kit::IntoElement {
        div()
            .w_full()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_1()
            .p_4()
            .child("Places")
            .child(
                div().flex().flex_col().gap_0p5().children(
                    self.places
                        .iter()
                        .map(|(path, icon)| sidebar_item(cx, path, icon)),
                ),
            )
    }

    fn devices(&self, cx: &mut gpui_kit::Context<FM>) -> impl gpui_kit::IntoElement {
        div()
            .w_full()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .p_4()
            .child("Devices")
            .child(
                div().flex().flex_col().gap_2().children(
                    self.devices
                        .iter()
                        .filter(|d| d.visible())
                        .map(|d| device_item(cx, d)),
                ),
            )
    }

    pub fn sidebar(&self, cx: &mut gpui_kit::Context<FM>) -> impl gpui_kit::IntoElement {
        div().w(px(220.)).h_full().flex_shrink_0().min_h_0().child(
            div()
                .id("sidebar-scroll")
                .size_full()
                .flex()
                .flex_col()
                .overflow_y_scrollbar()
                .child(self.places(cx))
                .child(self.devices(cx)),
        )
    }
}
