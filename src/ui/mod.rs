mod button;
mod consts;
mod separator;
mod theme;

pub use button::*;
pub use consts::*;
pub use separator::*;
pub use theme::*;

pub fn init(cx: &mut gpui::App) {
    Theme::dark().apply(cx);
}
