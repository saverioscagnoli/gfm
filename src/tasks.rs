use futures_util::StreamExt;
use traccia::error;

use crate::FM;
use crate::browser::Browser;
use crate::dev;
use crate::dev::Device;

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
