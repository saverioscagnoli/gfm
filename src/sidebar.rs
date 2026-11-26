use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, rgb,
};
use std::path::PathBuf;

use crate::{FM, assets::icon};

fn place(dir: PathBuf, cx: &mut Context<FM>, ic: Option<&'static str>) -> impl IntoElement {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "<unknown>".into());

    let id = SharedString::from(format!("place:{}", dir.display()));

    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .rounded_md()
        .hover(|style| style.bg(rgb(0x252525)))
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Err(e) = this.navigate(dir.clone(), cx) {
                eprintln!("{}", e);
            }
        }))
        .child(icon(ic.unwrap_or("file.svg")))
        .child(name)
}

pub fn sidebar(cx: &mut Context<FM>) -> impl IntoElement {
    let mut places = div().flex().flex_col().gap_1().text_color(rgb(0xffffff));

    if let Some(desktop) = dirs::desktop_dir() {
        places = places.child(place(desktop, cx, Some("desktop.svg")));
    }

    if let Some(documents) = dirs::document_dir() {
        places = places.child(place(documents, cx, Some("documents.svg")));
    }

    if let Some(downloads) = dirs::download_dir() {
        places = places.child(place(downloads, cx, Some("downloads.svg")));
    }

    if let Some(music) = dirs::audio_dir() {
        places = places.child(place(music, cx, Some("music.svg")));
    }

    if let Some(pictures) = dirs::picture_dir() {
        places = places.child(place(pictures, cx, Some("pictures.svg")));
    }

    if let Some(public) = dirs::public_dir() {
        places = places.child(place(public, cx, Some("public.svg")));
    }

    if let Some(templates) = dirs::template_dir() {
        places = places.child(place(templates, cx, Some("templates.svg")));
    }

    if let Some(videos) = dirs::video_dir() {
        places = places.child(place(videos, cx, Some("videos.svg")));
    }

    div()
        .id("sidebar")
        .w_1_5()
        .h_full()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .text_color(rgb(0xffffff))
        .child("Places")
        .child(places)
        .child("Devices")
}
