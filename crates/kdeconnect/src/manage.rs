//! What the window manages on a device: its plugin switches (kdeconnectd's
//! per-device plugin config, core/device.h), looking for devices again
//! (core/daemon.h) and the notifications it forwarded
//! (plugins/notifications: one object per notification under the plugin's
//! path).

use spectra_connect_core::model::{Notification, PluginState, plugins};

use super::{DAEMON_PATH, Kdc, device_path, iface, plugin, plugin_path, prop};

impl Kdc {
    /// Each of `supported`, on or off in kdeconnectd's config for the device.
    pub async fn plugin_states(
        &self,
        id: &str,
        supported: &[String],
    ) -> zbus::Result<Vec<PluginState>> {
        let path = device_path(id);
        let loaded: Vec<String> = self
            .call(&path, iface::DEVICE, "loadedPlugins", &())
            .await
            .unwrap_or_default();
        let mut out = Vec::new();
        for p in supported {
            let enabled: bool = self
                .call(&path, iface::DEVICE, "isPluginEnabled", &(p.as_str(),))
                .await?;
            out.push(PluginState {
                id: p.clone(),
                name: plugins::name(p),
                enabled,
                loaded: loaded.contains(p),
            });
        }
        PluginState::sort(&mut out);
        Ok(out)
    }

    /// Writes the switch to the device's plugin config; kdeconnectd reloads
    /// its plugins (`pluginsChanged`).
    pub async fn set_plugin(&self, id: &str, plugin: &str, on: bool) -> zbus::Result<()> {
        self.send(
            &device_path(id),
            iface::DEVICE,
            "setPluginEnabled",
            &(plugin, on),
        )
        .await
    }

    /// Every link provider looks for devices again.
    pub async fn force_on_network_change(&self) -> zbus::Result<()> {
        self.send(DAEMON_PATH, iface::DAEMON, "forceOnNetworkChange", &())
            .await
    }

    /// The forwarded notifications kdeconnectd holds for the device.
    pub async fn notifications(&self, id: &str) -> zbus::Result<Vec<Notification>> {
        let base = plugin_path(id, plugin::NOTIFICATIONS);
        let ids: Vec<String> = self
            .call(&base, iface::NOTIFICATIONS, "activeNotifications", &())
            .await?;
        let mut out = Vec::new();
        for n in ids {
            // One that went meanwhile is left out.
            let Ok(p) = self
                .props(&format!("{base}/{n}"), iface::NOTIFICATION)
                .await
            else {
                continue;
            };
            out.push(Notification {
                app: prop(&p, "appName").unwrap_or_default(),
                title: prop(&p, "title").unwrap_or_default(),
                text: prop(&p, "text").unwrap_or_default(),
                replyable: !prop::<String>(&p, "replyId").unwrap_or_default().is_empty(),
                dismissable: prop(&p, "dismissable").unwrap_or(false),
                id: n,
            });
        }
        Ok(out)
    }
}
