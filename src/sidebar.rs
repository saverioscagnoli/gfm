use std::path::Path;

use gpui_kit::{
    InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, private::serde_json::de, rgb,
};
use traccia::{error, info};

use crate::{FM, assets::icon, nav};

fn sidebar_item<P>(
    cx: &mut gpui_kit::Context<FM>,
    path: P,
    ic: &'static str,
) -> gpui_kit::Stateful<gpui_kit::Div>
where
    P: AsRef<Path>,
{
    let path = path.as_ref().to_path_buf();
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| String::from("?"));

    let id = gpui_kit::SharedString::from(path.to_string_lossy().into_owned());

    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .px_4()
        .py_2()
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

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_between()
        .px_4()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0x252525)))
        .active(|style| style.bg(rgb(0x363636)))
        .on_click(cx.listener(move |this, _, win, cx| {
            this.open_device(device.clone(), win, cx);
        }))
        .child(div().flex().gap_2().child(icon(ic)).child(name))
        .when(show_eject, |el| el.child(icon("eject.svg")))
}

impl FM {
    fn places(&self, cx: &mut gpui_kit::Context<FM>) -> impl gpui_kit::IntoElement {
        div().flex().flex_col().gap_2().p_4().child("Places").child(
            div().flex().flex_col().gap_2().children(
                self.places
                    .iter()
                    .map(|(path, icon)| sidebar_item(cx, path, icon)),
            ),
        )
    }

    fn devices(&self, cx: &mut gpui_kit::Context<FM>) -> impl gpui_kit::IntoElement {
        div()
            .flex()
            .flex_col()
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
        div()
            .w_1_4()
            .h_full()
            .flex()
            .flex_col()
            .child(self.places(cx))
            .child(self.devices(cx))
    }
}
