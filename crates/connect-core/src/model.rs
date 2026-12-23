//! The devices as kdeconnectd knows them: one snapshot (`ConnectState`) that
//! the service sends whole on every change.

pub mod order;
pub mod plugins;
pub mod sms;
pub mod storage;

use serde::{Deserialize, Serialize};

pub use plugins::{Notification, PluginState};
pub use sms::{Attachment, Contact, Message, MessageKind};
pub use storage::{Storage, StorageDir};

/// Everything a client sees of KDE Connect.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConnectState {
    /// kdeconnectd answers on the session bus.
    pub available: bool,
    /// Known devices, paired ones and ones in reach: the paired ones in
    /// `order`'s order, then the rest by name (`order::sort`).
    pub devices: Vec<Device>,
    /// `[connect] devices` names devices: it sets the order, and the main
    /// device (`Device::main`) cannot be picked.
    #[serde(default, skip_serializing_if = "is_false")]
    pub order_set: bool,
    /// `[connect] decorations`: auto | app | system | none (empty: auto).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub decorations: String,
}

/// One device kdeconnectd knows (a phone, a tablet, a computer, a TV).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Device {
    /// kdeconnectd's id (stable across sessions).
    pub id: String,
    pub name: String,
    /// `phone`, `tablet`, `desktop`, `laptop`, `tv` or `unknown`.
    pub kind: String,
    /// Connected now (on the network or over Bluetooth).
    pub reachable: bool,
    pub paired: bool,
    pub pairing: Pairing,
    /// `None`: no battery plugin loaded or the device did not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery: Option<Battery>,
    /// `None`: no connectivity plugin loaded or no cellular network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<Network>,
    /// The commands the device offers to run on itself (remotecommands).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<Command>,
    /// What can be done with it now (its plugins loaded).
    #[serde(default)]
    pub can: Can,
    /// The device's storage (the SFTP plugin); `None` while not loaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<Storage>,
    /// Conversations whose newest message is unread on the phone and was not
    /// seen in the window. A count only: a host sees nothing of a message.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unread: u32,
    /// The verification key both sides show (kdeconnectd's `verificationKey`,
    /// 8 hex digits) while a pairing is in progress or the device is paired
    /// and in reach; empty otherwise.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    /// The plugins it offers (kdeconnectd's `supportedPlugins`), kept from
    /// when it was last in reach: kdeconnectd knows them only then.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported: Vec<String>,
    /// What it does once in reach (its supported plugins); `can` is what
    /// works now.
    #[serde(default)]
    pub has: Can,
    /// While away: when it was last in reach (unix ms; 0: unknown).
    /// 0 while in reach.
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub seen: i64,
    /// While away: the charge it last said (`battery` is `None` then).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_battery: Option<Battery>,
    /// The main device, picked at runtime (the window, `spectra-connect
    /// main`; kept in `devices.json`): first in the order, the default for
    /// commands and the menu while in reach. Never set while `order_set`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub main: bool,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn is_zero_i64(n: &i64) -> bool {
    *n == 0
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A pairing in progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pairing {
    #[default]
    None,
    /// We asked; the device has not answered yet.
    Requested,
    /// The device asks: accept or reject.
    Incoming,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battery {
    /// 0–100.
    pub charge: u8,
    pub charging: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Network {
    /// As the phone says: `5G`, `LTE`, `HSPA`, `UMTS`, `EDGE`, `GPRS`, …
    pub kind: String,
    /// 0–4 bars.
    pub strength: u8,
}

/// A command the device offers (KDE Connect's "Run command" on the phone).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub key: String,
    pub name: String,
    pub command: String,
}

/// The actions a device takes; each needs its plugin, which kdeconnectd
/// loads only while it is paired and reachable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Can {
    pub ping: bool,
    /// Find my phone: it rings at full volume.
    pub ring: bool,
    /// Files, URLs and text.
    pub share: bool,
    pub sms: bool,
    pub commands: bool,
    /// Its storage can be mounted (the SFTP plugin).
    pub browse: bool,
    /// It forwards its notifications here.
    pub notifications: bool,
}

impl ConnectState {
    /// The device `query` names: its id, its name (any case) or the start of
    /// either when only one fits. Empty: the first paired device in reach in
    /// the order (`order::paired`: the main device first, or `[connect]
    /// devices`), else the first paired one in it.
    pub fn find(&self, query: &str, order: &[String]) -> Result<&Device, String> {
        let query = query.trim();
        if query.is_empty() {
            return self.first(order);
        }
        let q = query.to_lowercase();
        if let Some(d) = self
            .devices
            .iter()
            .find(|d| d.id == query || d.name.to_lowercase() == q)
        {
            return Ok(d);
        }
        let starts: Vec<&Device> = self
            .devices
            .iter()
            .filter(|d| d.id.starts_with(query) || d.name.to_lowercase().starts_with(&q))
            .collect();
        match starts.as_slice() {
            [d] => Ok(d),
            [] => Err(format!(
                "no device {query:?} (spectra-connect status lists them)"
            )),
            _ => Err(format!(
                "{query:?} fits several devices: {}",
                names(starts.iter().copied())
            )),
        }
    }

    fn first(&self, order: &[String]) -> Result<&Device, String> {
        let paired = order::paired(&self.devices, order);
        if let Some(d) = paired.iter().find(|d| d.reachable).or(paired.first()) {
            return Ok(d);
        }
        if self.devices.iter().any(|d| d.paired) {
            return Err("no paired device in [connect] devices: name one".into());
        }
        Err("no paired device (pair one: spectra-connect app open)".into())
    }
}

fn names<'a>(ds: impl Iterator<Item = &'a Device>) -> String {
    ds.map(|d| d.name.as_str()).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: &str, name: &str, paired: bool, reachable: bool) -> Device {
        Device {
            id: id.into(),
            name: name.into(),
            paired,
            reachable,
            ..Default::default()
        }
    }

    fn order(o: &[&str]) -> Vec<String> {
        o.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn finds_by_id_name_and_unique_start() {
        let s = ConnectState {
            order_set: false,
            decorations: String::new(),
            available: true,
            devices: vec![
                dev("a1", "Pixel", true, true),
                dev("b2", "Tablet", true, false),
                dev("b3", "Tab old", false, false),
            ],
        };
        let all = order::all();
        assert_eq!(s.find("a1", &all).unwrap().name, "Pixel");
        assert_eq!(s.find("pixel", &all).unwrap().id, "a1");
        assert_eq!(s.find("Pix", &all).unwrap().id, "a1");
        assert!(s.find("tab", &all).unwrap_err().contains("several"));
        assert_eq!(s.find("tablet", &all).unwrap().id, "b2");
        assert!(s.find("nope", &all).unwrap_err().contains("no device"));
    }

    #[test]
    fn empty_takes_the_first_in_reach_in_the_order() {
        let mut s = ConnectState {
            order_set: false,
            decorations: String::new(),
            available: true,
            devices: vec![
                dev("a1", "Pixel", true, true),
                dev("b2", "Tablet", true, true),
                dev("c3", "Stranger", false, true),
            ],
        };
        assert_eq!(s.find("", &order(&["*"])).unwrap().id, "a1", "by name");
        assert_eq!(s.find(" ", &order(&["tablet", "*"])).unwrap().id, "b2");
        s.devices[1].reachable = false;
        assert_eq!(s.find("", &order(&["tablet", "*"])).unwrap().id, "a1");
        s.devices[0].reachable = false;
        assert_eq!(
            s.find("", &order(&["tablet", "*"])).unwrap().id,
            "b2",
            "none in reach: the first"
        );
        let e = s.find("", &order(&["nope"])).unwrap_err();
        assert!(e.contains("[connect] devices"), "{e}");
        s.devices[0].paired = false;
        s.devices[1].paired = false;
        assert!(
            s.find("", &order(&["*"]))
                .unwrap_err()
                .contains("no paired")
        );
    }
}
