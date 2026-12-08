use std::collections::HashSet;
use std::io;
use std::path::PathBuf;

use async_channel::Receiver;
use futures_util::StreamExt;
use notify::event::ModifyKind;
use notify::event::RenameMode;
use traccia::error;
use traccia::info;

use crate::FM;
use crate::browser::Browser;
use crate::dev;
use crate::dev::Device;
use crate::nav;

impl FM {
    pub fn watch_devices(cx: &gpui::Context<Self>) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            let connection = match udisks2::zbus::Connection::system().await {
                Ok(conn) => conn,
                Err(e) => {
                    error!("failed to connect to the system bus {}", e);
                    return;
                }
            };

            let mut signals = match dev::watch_devices(&connection).await {
                Ok(s) => s,
                Err(e) => {
                    error!("failed to watch UDisks: {}", e);
                    return;
                }
            };

            let client = match udisks2::Client::new_for_connection(connection).await {
                Ok(c) => c,
                Err(e) => {
                    error!("failed to create the UDisks client {}", e);
                    return;
                }
            };

            loop {
                match dev::list_devices(&client).await {
                    Ok(snapshot) => {
                        let updated = this.update(cx, |this, cx| {
                            this.devices.update(cx, |dev, _| {
                                dev.replace(snapshot);
                            });
                            cx.notify();
                        });

                        if updated.is_err() {
                            return;
                        }
                    }
                    Err(e) => error!("failed to list devices: {}", e),
                }

                match signals.next().await {
                    Some(Ok(_)) => {}
                    Some(Err(e)) => {
                        error!("UDisks signal stream failed: {}", e);
                        return;
                    }
                    None => return,
                }
            }
        })
    }

    pub fn watch_templates(
        cx: &mut gpui::Context<Self>,
        notify_rx: Receiver<(PathBuf, notify::EventKind)>,
    ) -> Option<gpui::Task<()>> {
        dirs::template_dir()?;

        Some(cx.spawn(async move |this, cx| {
            while let Ok((path, kind)) = notify_rx.recv().await {
                if this
                    .update(cx, |this, cx| {
                        this.templates.update(cx, |t, _| {
                            info!("entry changed in templates directory: {}", path.display());
                            match kind {
                                notify::EventKind::Create(_) => _ = t.insert(path),
                                notify::EventKind::Remove(_)
                                | notify::EventKind::Modify(ModifyKind::Name(RenameMode::From)) => {
                                    _ = t.remove(&path)
                                }
                                _ => {}
                            }
                        })
                    })
                    .is_err()
                {
                    break;
                }
            }
        }))
    }

    pub fn mount(
        cx: &mut gpui::App,
        device: Device,
        browser: gpui::Entity<Browser>,
    ) -> gpui::Task<()> {
        cx.spawn(async move |cx| {
            let res = async {
                let client = udisks2::Client::new().await?;
                device.mount(&client).await
            }
            .await;

            match res {
                Ok(path) => {
                    browser.update(cx, |browser, cx| browser.load(&path, cx));
                }
                Err(e) => {
                    error!("failed to mount {}: {}", device.path.display(), e);
                }
            }
        })
    }

    pub fn eject(cx: &mut gpui::App, device: Device) -> gpui::Task<()> {
        cx.spawn(async move |_cx| {
            let res = async {
                let client = udisks2::Client::new().await?;
                device.eject(&client).await
            }
            .await;

            if let Err(e) = res {
                error!("failed to eject {}: {}", device.path.display(), e);
            }
        })
    }
}

impl Browser {
    pub fn load_task(
        cx: &mut gpui::Context<Self>,
        req_id: u64,
        list_task: gpui::Task<io::Result<Vec<nav::Entry>>>,
    ) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            let res = list_task.await;
            let _ = this.update(cx, |this, cx| {
                if this.req_id != req_id {
                    return;
                }

                this.state.loading = false;

                match res {
                    Ok(e) => {
                        this.state.entries = e;
                        this.visible = this.visible_indices(cx);
                    }
                    Err(e) => error!("failed to list dir: {}", e),
                }

                cx.notify();
            });
        })
    }

    pub fn refresh_task(
        cx: &mut gpui::Context<Self>,
        req_id: u64,
        list_task: gpui::Task<io::Result<Vec<nav::Entry>>>,
    ) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            let res = list_task.await;

            let _ = this.update(cx, |this, cx| {
                if this.req_id != req_id {
                    return;
                }

                this.state.loading = false;

                match res {
                    Ok(e) => {
                        let paths = e.iter().map(|e| &e.path).collect::<HashSet<_>>();
                        this.selected.retain(|path| paths.contains(path));

                        if this
                            .selection_anchor
                            .as_ref()
                            .is_some_and(|path| !paths.contains(path))
                        {
                            this.selection_anchor = None;
                        }

                        this.state.entries = e;
                        this.visible = this.visible_indices(cx);
                    }
                    Err(e) => error!("failed to list directory: {}", e),
                }

                cx.notify();
            });
        })
    }

    pub fn watch_task(cx: &mut gpui::Context<Self>, notify_rx: Receiver<()>) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            while notify_rx.recv().await.is_ok() {
                if this.update(cx, |this, cx| this.refresh(cx)).is_err() {
                    break;
                }
            }
        })
    }
}
