//! Reading the whole state: the daemon's devices, each device's properties
//! and its loaded plugins' (battery, connectivity, commands).

use spectra_connect_core::model::{Battery, Can, Command, ConnectState, Device, Network, Pairing};

use super::{DAEMON_PATH, Kdc, Props, device_path, iface, plugin, plugin_path, prop};

impl Kdc {
    /// Everything now; `available` false while kdeconnectd is not on the bus.
    pub async fn snapshot(&self) -> ConnectState {
        if !self.running().await {
            return ConnectState::default();
        }
        // devices(onlyReachable, onlyPaired)
        let ids: Vec<String> = self
            .call(DAEMON_PATH, iface::DAEMON, "devices", &(false, false))
            .await
            .unwrap_or_default();
        let mut devices = Vec::new();
        for id in ids {
            // A device that went meanwhile is left out; the next change reads again.
            if let Ok(d) = self.device(&id).await {
                devices.push(d);
            }
        }
        devices.sort_by_key(|a| a.name.to_lowercase());
        ConnectState {
            order_set: false,
            decorations: String::new(),
            available: true,
            devices,
        }
    }

    pub async fn device(&self, id: &str) -> zbus::Result<Device> {
        let path = device_path(id);
        let p = self.props(&path, iface::DEVICE).await?;
        let loaded: Vec<String> = self
            .call(&path, iface::DEVICE, "loadedPlugins", &())
            .await
            .unwrap_or_default();
        let has = |pl: (&str, &str)| loaded.iter().any(|l| l == pl.0);
        let pairing = if prop(&p, "isPairRequestedByPeer").unwrap_or(false) {
            Pairing::Incoming
        } else if prop(&p, "isPairRequested").unwrap_or(false) {
            Pairing::Requested
        } else {
            Pairing::None
        };
        let reachable: bool = prop(&p, "isReachable").unwrap_or(false);
        let paired: bool = prop(&p, "isPaired").unwrap_or(false);
        let key = if pairing == Pairing::None && !(paired && reachable) {
            String::new()
        } else {
            prop(&p, "verificationKey").unwrap_or_default()
        };
        let mut supported: Vec<String> = prop(&p, "supportedPlugins").unwrap_or_default();
        supported.sort();
        let mut d = Device {
            id: id.to_owned(),
            name: prop(&p, "name").unwrap_or_default(),
            kind: prop(&p, "type").unwrap_or_else(|| "unknown".into()),
            reachable,
            paired,
            pairing,
            key,
            has: Can::of(&supported),
            supported,
            can: Can {
                ping: has(plugin::PING),
                ring: has(plugin::FIND),
                share: has(plugin::SHARE),
                sms: has(plugin::SMS),
                commands: has(plugin::COMMANDS),
                browse: has(plugin::SFTP),
                notifications: has(plugin::NOTIFICATIONS),
            },
            ..Default::default()
        };
        if has(plugin::BATTERY) {
            let b = self.plugin_props(id, plugin::BATTERY, iface::BATTERY).await;
            d.battery = battery(&b);
        }
        if has(plugin::NETWORK) {
            let n = self.plugin_props(id, plugin::NETWORK, iface::NETWORK).await;
            d.network = network(&n);
        }
        if has(plugin::COMMANDS) {
            let c = self
                .plugin_props(id, plugin::COMMANDS, iface::COMMANDS)
                .await;
            d.commands = commands(&prop::<Vec<u8>>(&c, "commands").unwrap_or_default());
        }
        if has(plugin::SFTP) {
            d.storage = Some(self.storage(id).await);
        }
        Ok(d)
    }

    async fn plugin_props(&self, id: &str, pl: (&str, &str), iface: &str) -> Props {
        self.props(&plugin_path(id, pl), iface)
            .await
            .unwrap_or_default()
    }
}

/// `charge` is -1 until the phone told (`hasBattery` false).
fn battery(p: &Props) -> Option<Battery> {
    let charge: i32 = prop(p, "charge")?;
    if charge < 0 || !prop(p, "hasBattery").unwrap_or(true) {
        return None;
    }
    Some(Battery {
        charge: charge.min(100) as u8,
        charging: prop(p, "isCharging").unwrap_or(false),
    })
}

/// Strength -1: no signal or not told; 0–4 bars otherwise.
fn network(p: &Props) -> Option<Network> {
    let strength: i32 = prop(p, "cellularNetworkStrength")?;
    if strength < 0 {
        return None;
    }
    Some(Network {
        kind: prop(p, "cellularNetworkType").unwrap_or_default(),
        strength: strength.min(4) as u8,
    })
}

/// The phone's command list: JSON `{"<key>": {"name": …, "command": …}}`
/// (models/remotecommandsmodel.cpp), by name.
pub fn commands(json: &[u8]) -> Vec<Command> {
    let Ok(serde_json::Value::Object(m)) = serde_json::from_slice(json) else {
        return Vec::new();
    };
    let mut out: Vec<Command> = m
        .into_iter()
        .map(|(key, v)| Command {
            name: v["name"].as_str().unwrap_or(&key).to_owned(),
            command: v["command"].as_str().unwrap_or_default().to_owned(),
            key,
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_by_name() {
        let c = commands(br#"{"k2":{"name":"Lock","command":"lock"},"k1":{"name":"Beep"}}"#);
        assert_eq!(
            c.iter().map(|c| (&*c.key, &*c.name)).collect::<Vec<_>>(),
            [("k1", "Beep"), ("k2", "Lock")]
        );
        assert!(commands(b"{}").is_empty());
        assert!(commands(b"nonsense").is_empty());
    }
}
