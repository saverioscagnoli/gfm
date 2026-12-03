use gpui_kit as gpui;

use std::borrow::Cow;

use gpui::AssetSource;
use gpui::SharedString;
use gpui::Styled;
use gpui::component::Icon;
use gpui::px;
use gpui::rgb;
use gpui::svg;
use rust_embed::RustEmbed;

const MENU_ICON_GAP: f32 = 5.0;

#[derive(RustEmbed)]
#[folder = "assets/"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|f| f.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter(|f| f.starts_with(path))
            .map(|f| SharedString::from(f.into_owned()))
            .collect())
    }
}

pub fn icon(path: &str) -> gpui::Svg {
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

pub fn check_menu_icon(checked: bool) -> Icon {
    Icon::default()
        .path(gpui::SharedString::from("icons/check.svg"))
        .size(px(16.))
        .mx(px(MENU_ICON_GAP))
        .opacity(if checked { 1. } else { 0. })
}

pub fn radio_menu_icon(selected: bool) -> Icon {
    Icon::default()
        .path(gpui::SharedString::from("icons/dot.svg"))
        .size(px(16.))
        .mx(px(MENU_ICON_GAP))
        .opacity(if selected { 1. } else { 0. })
}
