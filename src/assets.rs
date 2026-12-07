use std::borrow::Cow;

use gpui::Styled;
use gpui::svg;
use rust_embed::Embed;
use traccia::warn;

use crate::ui;
use crate::ui::DEFAULT_ICON_SIZE;

#[derive(Embed)]
#[folder = "assets/"]
pub struct Assets;

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|file| file.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        let directory = path.trim_end_matches('/');

        Ok(Self::iter()
            .filter(|name| {
                let parent = name.rsplit_once('/').map_or("", |(parent, _)| parent);
                parent == directory
            })
            .map(|name| gpui::SharedString::from(name.into_owned()))
            .collect())
    }
}

#[derive(gpui::IntoElement)]
#[derive(Debug, Clone, Copy)]
pub struct Icon {
    name: &'static str,
    size: gpui::Pixels,
}

impl Icon {
    pub fn new(name: &'static str) -> Self {
        if name.ends_with(".svg") {
            warn!("icon names must not end with an extension, use only the filename");
        }

        Self {
            name,
            size: DEFAULT_ICON_SIZE,
        }
    }

    pub fn size(mut self, size: gpui::Pixels) -> Self {
        self.size = size;
        self
    }
}

impl gpui::RenderOnce for Icon {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();

        svg()
            .path(format!("icons/{}.svg", self.name))
            .size(self.size)
            .flex_shrink_0()
            .text_color(theme.foreground)
    }
}
