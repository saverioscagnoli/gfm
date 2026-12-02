use std::borrow::Cow;

use gpui_kit::AssetSource;
use gpui_kit::SharedString;
use gpui_kit::Styled;
use gpui_kit::component::Icon;
use gpui_kit::px;
use gpui_kit::rgb;
use gpui_kit::svg;
use rust_embed::RustEmbed;

const MENU_ICON_GAP: f32 = 5.0;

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

pub fn menu_icon(path: &str) -> Icon {
    Icon::default()
        .path(SharedString::from(format!("icons/{path}")))
        .size(px(16.))
        .mx(px(MENU_ICON_GAP))
}
