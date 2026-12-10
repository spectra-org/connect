//! What kdeconnectd forgets while a device is away: its supported plugins
//! (known only once it said hello), when it was last in reach and its last
//! charge. Kept in the state dir (`devices.json`) for the away page.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use spectra_connect_core::model::{Battery, Can, ConnectState};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Known {
    #[serde(default)]
    supported: Vec<String>,
    /// Unix ms.
    #[serde(default)]
    seen: i64,
    #[serde(default)]
    battery: Option<Battery>,
}

#[derive(Default)]
pub struct Memory {
    path: Option<PathBuf>,
    devices: BTreeMap<String, Known>,
}

/// `seen` is saved at most this often while nothing else changes.
const SAVE_SEEN_MS: i64 = 5 * 60 * 1000;

impl Memory {
    pub fn load(path: Option<PathBuf>) -> Memory {
        let devices = path
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice::<File>(&b).ok())
            .map(|f| f.devices)
            .unwrap_or_default();
        Memory { path, devices }
    }

    /// Learns from the paired devices in reach, then fills in the away ones.
    pub fn apply(&mut self, s: &mut ConnectState, now: i64) {
        let mut dirty = false;
        for d in s.devices.iter_mut().filter(|d| d.paired) {
            let k = self.devices.entry(d.id.clone()).or_default();
            if d.reachable {
                let before = k.clone();
                if !d.supported.is_empty() {
                    k.supported = d.supported.clone();
                }
                if d.battery.is_some() {
                    k.battery = d.battery;
                }
                dirty |= k.supported != before.supported
                    || k.battery.map(|b| b.charge) != before.battery.map(|b| b.charge)
                    || now - before.seen > SAVE_SEEN_MS;
                k.seen = now;
            } else {
                if d.supported.is_empty() {
                    d.supported = k.supported.clone();
                    d.has = Can::of(&d.supported);
                }
                d.last_battery = k.battery;
                d.seen = k.seen;
            }
        }
        // Gone for good (unpaired): forgotten.
        let before = self.devices.len();
        self.devices
            .retain(|id, _| s.devices.iter().any(|d| &d.id == id && d.paired));
        if dirty || self.devices.len() != before {
            self.save();
        }
    }

    /// Kept now (the service stops).
    pub fn save(&self) {
        let Some(p) = &self.path else {
            return;
        };
        let f = File {
            version: 1,
            devices: self.devices.clone(),
        };
        let r = p
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(p, serde_json::to_vec(&f).unwrap_or_default()));
        if let Err(e) = r {
            eprintln!("connect: writing {}: {e}", p.display());
        }
    }
}

#[derive(Serialize, Deserialize)]
struct File {
    version: u32,
    devices: BTreeMap<String, Known>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_connect_core::model::Device;

    fn state(reachable: bool) -> ConnectState {
        ConnectState {
            available: true,
            devices: vec![Device {
                id: "p".into(),
                paired: true,
                reachable,
                supported: if reachable {
                    vec!["kdeconnect_ping".into()]
                } else {
                    Vec::new()
                },
                battery: reachable.then_some(Battery {
                    charge: 40,
                    charging: false,
                }),
                ..Default::default()
            }],
        }
    }

    #[test]
    fn an_away_device_keeps_its_plugins_charge_and_last_seen_across_restarts() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("connect/devices.json");
        let mut m = Memory::load(Some(p.clone()));
        let mut s = state(true);
        m.apply(&mut s, 1000);
        assert_eq!(s.devices[0].seen, 0, "in reach: now");
        assert_eq!(s.devices[0].last_battery, None, "in reach: battery says it");
        let mut m = Memory::load(Some(p));
        let mut s = state(false);
        m.apply(&mut s, 9000);
        let d = &s.devices[0];
        assert_eq!(d.seen, 1000);
        assert_eq!(d.supported, ["kdeconnect_ping"]);
        assert!(d.has.ping && !d.has.ring);
        assert_eq!(d.last_battery.map(|b| b.charge), Some(40));
        s.devices[0].paired = false;
        m.apply(&mut s, 9100);
        assert!(m.devices.is_empty(), "unpaired: forgotten");
    }
}
