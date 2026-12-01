use std::borrow::Cow;

use gpui::{AssetSource, Styled, px, rgb, svg};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "assets/"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|f| f.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(Self::iter()
            .filter(|f| f.starts_with(path))
            .map(|f| gpui::SharedString::from(f.into_owned()))
            .collect())
    }
}

pub fn icon(path: &'static str) -> impl gpui::IntoElement {
    svg()
        .path(path)
        .size(px(20.))
        .flex_shrink_0()
        .text_color(rgb(0xffffff))
}
