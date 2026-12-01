mod assets;
mod bottombar;
mod files;
mod nav;
mod navbar;
mod sidebar;
mod topbar;
mod ui;

use gpui::{div, prelude::*, px, rgb};
use std::{
    io,
    path::{Path, PathBuf},
};

use crate::assets::Assets;

struct FM {
    current: PathBuf,
    entries: Vec<nav::Entry>,
    places: Vec<(PathBuf, &'static str)>,
}

impl FM {
    fn new(_cx: &mut gpui::Context<Self>) -> io::Result<Self> {
        let path = None.unwrap_or_else(|| PathBuf::from("/"));
        let places = [
            (dirs::desktop_dir(), "desktop.svg"),
            (dirs::document_dir(), "documents.svg"),
            (dirs::download_dir(), "downloads.svg"),
            (dirs::audio_dir(), "music.svg"),
            (dirs::picture_dir(), "pictures.svg"),
            (dirs::public_dir(), "public.svg"),
            (dirs::template_dir(), "templates.svg"),
            (dirs::video_dir(), "videos.svg"),
        ]
        .into_iter()
        .filter_map(|(path, icon)| path.map(|path| (path, icon)))
        .collect::<Vec<_>>();

        Ok(Self {
            entries: nav::list(&path)?,
            current: path,
            places,
        })
    }

    fn navigate<P>(&mut self, path: P, cx: &mut gpui::Context<Self>) -> io::Result<()>
    where
        P: AsRef<Path>,
    {
        self.entries = nav::list(&path)?;
        self.current = path.as_ref().to_path_buf();

        cx.notify();

        Ok(())
    }
}

impl gpui::Render for FM {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x181818))
            .text_color(rgb(0xffffff))
            .flex()
            .flex_col()
            .child(self.topbar())
            .child(ui::h_separator())
            .child(self.navbar())
            .child(ui::h_separator())
            .child(
                div()
                    .w_full()
                    .h_full()
                    .flex()
                    .child(self.sidebar(cx))
                    .child(ui::v_separator())
                    .child(self.files(cx)),
            )
            .child(ui::h_separator())
            .child(self.bottombar())
    }
}

fn main() {
    _ = traccia::init(traccia::Config::default().with_min_level(traccia::debug_or_info!()));

    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut gpui::App| {
            let bounds = gpui::Bounds::centered(None, gpui::size(px(1280.), px(720.)), cx);

            cx.open_window(
                gpui::WindowOptions {
                    window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|cx| FM::new(cx).unwrap()),
            )
            .unwrap();

            cx.activate(true);
        });
}
