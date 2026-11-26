mod assets;
mod navigation;
mod sidebar;

use gpui::*;
use std::{fs, io, path::PathBuf};

use crate::{assets::Assets, navigation::Entry, sidebar::sidebar};

struct FM {
    path: PathBuf,
    files: Vec<Entry>,
}

impl FM {
    fn new(cx: &mut Context<Self>) -> io::Result<Self> {
        let path = PathBuf::from("/home/svscagn");
        let mut this = Self {
            path: PathBuf::from("/home/svscagn"),
            files: Vec::new(),
        };

        this.navigate(path, cx)?;

        Ok(this)
    }

    fn navigate(&mut self, path: PathBuf, cx: &mut Context<Self>) -> io::Result<()> {
        let files = fs::read_dir(&path)?
            .map(|e| e.map(|e| Entry::from_dir_entry(e))?)
            .collect::<io::Result<Vec<_>>>()?;

        self.path = path;
        self.files = files;

        cx.notify();

        Ok(())
    }
}

impl Render for FM {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().child(sidebar(cx)).child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .children(self.files.iter().enumerate().map(|(i, e)| {
                    let path = e.path().to_path_buf();

                    div()
                        .id(("file", i))
                        .flex()
                        .gap_2()
                        .text_color(rgb(0xffffff))
                        .child(e.icon())
                        .child(format!("{}", e.name()))
                        .hover(|style| style.bg(rgb(0x252525)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Err(e) = this.navigate(path.clone(), cx) {
                                eprintln!("{}", e);
                            }
                        }))
                })),
        )
    }
}

fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1280.), px(720.)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|cx| FM::new(cx).unwrap()),
        )
        .unwrap();

        cx.activate(true);
    });
}
