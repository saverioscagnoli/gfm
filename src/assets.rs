use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString, Styled, px, rgb, svg};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "assets/"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|f| f.data))
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter(|f| f.starts_with(path))
            .map(|f| SharedString::from(f.into_owned()))
            .collect())
    }
}

pub fn icon(path: &str) -> gpui_kit::Svg {
    svg()
        .path(SharedString::from(format!("icons/{path}")))
        .size(px(20.))
        .flex_shrink_0()
        .text_color(rgb(0xffffff))
}
