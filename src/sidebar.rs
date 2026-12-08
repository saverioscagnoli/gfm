use std::path::PathBuf;

use gpui::AppContext;
use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;

use crate::FM;
use crate::assets::Icon;
use crate::browser::Browser;
use crate::dev;
use crate::ui;
use crate::ui::SIDEBAR_ICON_SIZE;
use crate::util;

#[derive(gpui::IntoElement)]
pub struct Sidebar {
    browser: gpui::Entity<Browser>,
    places: gpui::Entity<Vec<(PathBuf, Icon)>>,
    devices: gpui::Entity<dev::Devices>,
}

impl Sidebar {
    pub fn new(
        browser: &gpui::Entity<Browser>,
        places: &gpui::Entity<Vec<(PathBuf, Icon)>>,
        devices: &gpui::Entity<dev::Devices>,
    ) -> Self {
        Self {
            browser: gpui::Entity::clone(&browser),
            places: gpui::Entity::clone(&places),
            devices: gpui::Entity::clone(&devices),
        }
    }

    fn place(
        &self,
        cx: &gpui::App,
        path: &std::path::Path,
        icon: Icon,
    ) -> Option<gpui::Stateful<gpui::Div>> {
        let theme = cx.global::<ui::Theme>();
        let browser = gpui::Entity::clone(&self.browser);
        let name = path.file_name()?.to_string_lossy().into_owned();
        let path = path.to_path_buf();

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

    fn device(&self, cx: &gpui::App, device: &dev::Device) -> gpui::Stateful<gpui::Div> {
        let theme = cx.global::<ui::Theme>();
        let open_device = device.clone();
        let browser = gpui::Entity::clone(&self.browser);
        let open_browser = gpui::Entity::clone(&self.browser);
        let mounted = device.is_mounted();

        let header = div()
            .w_full()
            .flex()
            .items_center()
            .gap_2()
            .child(device.icon().size(SIDEBAR_ICON_SIZE))
            .child(div().flex_1().min_w_0().truncate().child(device.name()))
            .when(device.ejectable, |header| {
                let action_device = device.clone();
                let action_browser = browser.clone();
                let (icon, label) = if mounted {
                    ("eject", "Eject device")
                } else {
                    ("plug", "Mount device")
                };

                header.child(
                    div()
                        .id(format!("action-{}", device.drive_id))
                        .block_mouse_except_scroll()
                        .w_6()
                        .h_6()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .cursor_pointer()
                        .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(label)).into())
                        .hover(|s| s.bg(theme.surface_pressed))
                        .child(Icon::new(icon).size(px(16.)))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();

                            if mounted {
                                FM::eject(cx, action_device.clone()).detach();
                            } else {
                                FM::mount(cx, action_device.clone(), action_browser.clone())
                                    .detach();
                            }
                        }),
                )
            });

        div()
            .id(format!("device-{}", device.drive_id))
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .hover(|s| s.bg(theme.surface_hover))
            .active(|s| s.bg(theme.surface_pressed))
            .child(header)
            .when_some(device.display_usage(), |card, usage| {
                card.when(usage.total > 0, |card| {
                    let fraction = usage.used as f32 / usage.total as f32;
                    card.child(ui::ProgressBar::new(fraction))
                })
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!(
                            "{} used out of {}",
                            util::format_size(usage.used),
                            util::format_size(usage.total),
                        )),
                )
            })
            .on_click(move |_, _, cx| {
                if let Some(path) = open_device.mount_point() {
                    open_browser.update(cx, |browser, cx| browser.load(&path, cx));
                } else {
                    FM::mount(cx, open_device.clone(), open_browser.clone()).detach();
                }
            })
    }
}

impl gpui::RenderOnce for Sidebar {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let theme = cx.global::<ui::Theme>();
        let places = self
            .places
            .read(cx)
            .iter()
            .filter_map(|(path, icon)| self.place(cx, path, *icon));

        let devices = self
            .devices
            .read(cx)
            .iter()
            .filter(|d| d.visible())
            .map(|d| self.device(cx, d));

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
            .child(div().flex().flex_col().gap_4().children(devices))
    }
}
