use std::cell::Cell;
use std::rc::Rc;

use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Styled;
use gpui::div;
use gpui::px;

use crate::ui::SCROLL_THUMB_MIN_HEIGHT;
use crate::ui::SCROLLBAR_WIDTH;
use crate::ui::ZERO_PX;

#[derive(Default)]
pub struct ScrollbarList {
    scroll: gpui::UniformListScrollHandle,
    grab: Rc<Cell<Option<gpui::Pixels>>>,
}

impl ScrollbarList {
    fn scrollbar(&self, content_height: gpui::Pixels, color: gpui::Rgba) -> gpui::AnyElement {
        let scroll = self.scroll.0.borrow().base_handle.clone();
        let grab = self.grab.clone();

        gpui::canvas(
            |_, _, _| (),
            move |track, _, win, _cx| {
                let track_height = track.size.height;

                if track_height <= ZERO_PX || content_height <= track_height {
                    grab.set(None);
                    return;
                }

                let min_thumb_height = SCROLL_THUMB_MIN_HEIGHT.min(track_height * 0.5);
                let thumb_height =
                    (track_height * (track_height / content_height)).max(min_thumb_height);

                let travel = track_height - thumb_height;
                let max_scroll = content_height - track_height;
                let progress = (-scroll.offset().y / max_scroll).clamp(0., 1.);
                let thumb_y = track.origin.y + travel * progress;

                let inset = px(2.).min(track.size.width * 0.25);
                let thumb = gpui::Bounds::new(
                    gpui::point(track.origin.x + inset, thumb_y),
                    gpui::size(track.size.width - inset * 2, thumb_height),
                );

                win.paint_quad(gpui::fill(thumb, color));

                let down_grab = grab.clone();
                let down_scroll = scroll.clone();

                win.on_mouse_event(move |ev: &gpui::MouseDownEvent, phase, win, _cx| {
                    if !phase.bubble() || ev.button != gpui::MouseButton::Left {
                        return;
                    }

                    if !track.contains(&ev.position) || travel <= ZERO_PX {
                        down_grab.set(None);
                        return;
                    }

                    let pointer_y = ev.position.y - track.origin.y;

                    if thumb.contains(&ev.position) || travel <= ZERO_PX {
                        down_grab.set(Some(ev.position.y - thumb_y));
                        return;
                    }

                    let top = (pointer_y - thumb_height * 0.5).clamp(ZERO_PX, travel);
                    down_scroll.set_offset(gpui::point(
                        down_scroll.offset().x,
                        -max_scroll * (top / travel),
                    ));
                    down_grab.set(Some(pointer_y - top));
                    win.refresh();
                });

                let move_grab = grab.clone();
                let move_scroll = scroll.clone();

                win.on_mouse_event(move |ev: &gpui::MouseMoveEvent, phase, win, _cx| {
                    if !phase.bubble() || travel <= ZERO_PX {
                        return;
                    }

                    if ev.pressed_button != Some(gpui::MouseButton::Left) {
                        move_grab.set(None);
                        return;
                    }

                    let Some(grab_y) = move_grab.get() else {
                        return;
                    };

                    let top = (ev.position.y - track.origin.y - grab_y).clamp(ZERO_PX, travel);

                    move_scroll.set_offset(gpui::point(
                        move_scroll.offset().x,
                        -max_scroll * (top / travel),
                    ));

                    win.refresh();
                });

                let up_grab = grab.clone();

                win.on_mouse_event(move |ev: &gpui::MouseUpEvent, _, _, _| {
                    if ev.button == gpui::MouseButton::Left {
                        up_grab.set(None);
                    }
                });
            },
        )
        .w(SCROLLBAR_WIDTH)
        .h_full()
        .flex_shrink_0()
        .into_any_element()
    }

    pub fn wrap(
        &self,
        list: gpui::UniformList,
        row_count: usize,
        row_height: gpui::Pixels,
        thumb_color: gpui::Rgba,
    ) -> gpui::Div {
        let content_height = row_height * row_count as f32;

        div()
            .min_w_0()
            .min_h_0()
            .h_full()
            .flex()
            .flex_row()
            .flex_1()
            .overflow_hidden()
            .child(list.track_scroll(&self.scroll).min_w_0().h_full().flex_1())
            .child(self.scrollbar(content_height, thumb_color))
    }
}
