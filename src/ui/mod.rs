mod button;
mod consts;
mod scroll;
mod separator;
mod theme;

pub use button::*;
pub use consts::*;
pub use scroll::*;
pub use separator::*;
pub use theme::*;

pub fn init(cx: &mut gpui::App) {
    Theme::dark().apply(cx);
}
