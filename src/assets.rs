use gpui::*;
use rust_embed::RustEmbed;
use std::borrow::Cow;

#[derive(RustEmbed)]
#[folder = "assets/"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|file| file.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter(|file| file.starts_with(path))
            .map(|file| SharedString::from(file.into_owned()))
            .collect())
    }
}

pub fn icon(path: &'static str) -> impl IntoElement {
    svg()
        .path(path)
        .size(px(20.))
        .flex_shrink_0()
        .text_color(rgb(0xffffff))
}
