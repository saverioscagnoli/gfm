use std::borrow::Cow;

use gpui::Styled;
use gpui::svg;
use traccia::warn;

use crate::ui;
use crate::ui::DEFAULT_ICON_SIZE;

#[rustfmt::skip]
const ICONS: &[(&str, &[u8])] = &[
    ("icons/file.svg", include_bytes!("../assets/icons/file.svg")),
    ("icons/folder.svg", include_bytes!("../assets/icons/folder.svg")),
];

pub struct Assets;

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find_map(|&(name, bytes)| (name == path).then_some(Cow::Borrowed(bytes))))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        let directory = path.trim_end_matches('/');

        Ok(ICONS
            .iter()
            .filter_map(|&(name, _)| {
                let (parent, _) = name.rsplit_once('/')?;
                (parent == directory).then(|| gpui::SharedString::from(name))
            })
            .collect())
    }
}

#[derive(gpui::IntoElement)]
pub struct Icon {
    name: &'static str,
}

impl Icon {
    pub fn new(name: &'static str) -> Self {
        if name.ends_with(".svg") {
            warn!("icon names must not end with an extension, use only the filename");
        }

        Self { name }
    }
}

impl gpui::RenderOnce for Icon {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();

        svg()
            .path(format!("icons/{}.svg", self.name))
            .size(DEFAULT_ICON_SIZE)
            .flex_shrink_0()
            .text_color(theme.foreground)
    }
}
