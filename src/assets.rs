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
    ("icons/house.svg", include_bytes!("../assets/icons/house.svg")),
    ("icons/dock.svg", include_bytes!("../assets/icons/dock.svg")),
    ("icons/book-open.svg", include_bytes!("../assets/icons/book-open.svg")),
    ("icons/download.svg", include_bytes!("../assets/icons/download.svg")),
    ("icons/music.svg", include_bytes!("../assets/icons/music.svg")),
    ("icons/book-image.svg", include_bytes!("../assets/icons/book-image.svg")),
    ("icons/users.svg", include_bytes!("../assets/icons/users.svg")),
    ("icons/book-dashed.svg", include_bytes!("../assets/icons/book-dashed.svg")),
    ("icons/video.svg", include_bytes!("../assets/icons/video.svg")),
    ("icons/hard-drive.svg", include_bytes!("../assets/icons/hard-drive.svg")),
    ("icons/disc.svg", include_bytes!("../assets/icons/disc.svg")),
    ("icons/usb.svg", include_bytes!("../assets/icons/usb.svg")),
    ("icons/eject.svg", include_bytes!("../assets/icons/eject.svg")),
    ("icons/plug.svg", include_bytes!("../assets/icons/plug.svg")),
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
