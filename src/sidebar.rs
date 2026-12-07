use std::path::PathBuf;

use gpui::AppContext;
use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use udisks2::zbus::zvariant::export::serde::de;

use crate::FM;
use crate::assets::Icon;
use crate::browser::Browser;
use crate::dev;
use crate::ui;
use crate::ui::SIDEBAR_ICON_SIZE;

pub struct Sidebar {
    places: Vec<(PathBuf, Icon)>,
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            places: [
                (dirs::home_dir(), Icon::new("house")),
                (dirs::desktop_dir(), Icon::new("dock")),
                (dirs::document_dir(), Icon::new("book-open")),
                (dirs::download_dir(), Icon::new("download")),
                (dirs::audio_dir(), Icon::new("music")),
                (dirs::picture_dir(), Icon::new("book-image")),
                (dirs::public_dir(), Icon::new("users")),
                (dirs::template_dir(), Icon::new("book-dashed")),
                (dirs::video_dir(), Icon::new("video")),
            ]
            .into_iter()
            .filter_map(|(path, icon)| path.map(|p| (p, icon)))
            .collect(),
        }
    }

    fn place(
        path: &std::path::Path,
        icon: Icon,
        theme: &ui::Theme,
        browser: &gpui::Entity<Browser>,
    ) -> Option<gpui::Stateful<gpui::Div>> {
        let name = path.file_name()?.to_string_lossy().into_owned();
        let path = path.to_path_buf();
        let browser = gpui::Entity::clone(browser);

        Some(
            div()
                .id(format!("place-{}", name))
                .w_full()
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .hover(|s| s.bg(theme.surface_hover))
                .active(|s| s.bg(theme.surface_pressed))
                .on_click(move |_, _, cx| {
                    browser.update(cx, |browser, cx| browser.load(&path, cx));
                })
                .child(icon.size(SIDEBAR_ICON_SIZE))
                .child(name),
        )
    }

    fn device(
        device: &dev::Device,
        theme: &ui::Theme,
        browser: &gpui::Entity<Browser>,
    ) -> gpui::Stateful<gpui::Div> {
        let open_device = device.clone();
        let open_browser = browser.clone();
        let label = if device.is_mounted() {
            "Eject device"
        } else {
            "Mount device"
        };

        let row = div()
            .id(format!("open-{}", device.drive_id))
            .w_full()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .when(device.ejectable, |row| row.pr_8())
            .rounded_md()
            .cursor_pointer()
            .hover(|s| s.bg(theme.surface_hover))
            .active(|s| s.bg(theme.surface_pressed))
            .child(device.icon().size(SIDEBAR_ICON_SIZE))
            .child(device.name())
            .on_click(move |_, _, cx| {
                if let Some(path) = open_device.mount_point() {
                    open_browser.update(cx, |browser, cx| browser.load(&path, cx));
                } else {
                    FM::mount(cx, open_device.clone(), open_browser.clone()).detach();
                }
            });

        div()
            .id(format!("device-{}", device.drive_id))
            .relative()
            .w_full()
            .child(row)
            .when(device.ejectable, |wrapper| {
                let mounted = device.is_mounted();
                let action_device = device.clone();
                let action_browser = browser.clone();
                let icon = if mounted { "eject" } else { "plug" };

                wrapper.child(
                    div()
                        .id(format!("action-{}", device.drive_id))
                        .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(label)).into())
                        .absolute()
                        .right_0()
                        .top_0()
                        .bottom_0()
                        .w_8()
                        .flex()
                        .items_center()
                        .justify_center()
                        .block_mouse_except_scroll()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.surface_hover))
                        .active(|s| s.bg(theme.surface_pressed))
                        .child(Icon::new(icon).size(SIDEBAR_ICON_SIZE))
                        .on_click(move |_, _, cx| {
                            if mounted {
                                FM::eject(cx, action_device.clone()).detach();
                            } else {
                                FM::mount(cx, action_device.clone(), action_browser.clone())
                                    .detach();
                            }
                        }),
                )
            })
    }
    pub fn render(
        &self,
        theme: &ui::Theme,
        browser: &gpui::Entity<Browser>,
        devices: &[dev::Device],
    ) -> impl gpui::IntoElement {
        let places = self
            .places
            .iter()
            .filter_map(|(path, icon)| Self::place(path, *icon, theme, browser));

        let devices = devices
            .iter()
            .filter(|d| d.visible())
            .map(|d| Self::device(d, theme, browser));

        div()
            .w(ui::SIDEBAR_WIDTH)
            .h_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .bg(theme.surface)
            .child("Places")
            .child(div().children(places))
            .child("Devices")
            .child(div().children(devices))
    }
}
