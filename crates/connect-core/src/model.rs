//! The phones as kdeconnectd knows them: one snapshot (`ConnectState`) that the
//! service sends whole on every change.

pub mod sms;
pub mod storage;

use serde::{Deserialize, Serialize};

pub use sms::{Attachment, Contact, Message, MessageKind};
pub use storage::{Storage, StorageDir};

/// Everything a client sees of KDE Connect.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConnectState {
    /// kdeconnectd answers on the session bus.
    pub available: bool,
    /// Known devices, paired ones and ones in reach; by name.
    pub devices: Vec<Device>,
}

/// One device kdeconnectd knows (usually a phone).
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
    /// `None`: no battery plugin loaded or the phone did not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery: Option<Battery>,
    /// `None`: no connectivity plugin loaded or no cellular network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<Network>,
    /// The commands the phone offers to run on itself (remotecommands).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<Command>,
    /// What can be done with it now (its plugins loaded).
    #[serde(default)]
    pub can: Can,
    /// The phone's storage (the SFTP plugin); `None` while not loaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<Storage>,
    /// Conversations whose newest message is unread on the phone and was not
    /// seen in the window. A count only: a host sees nothing of a message.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unread: u32,
    /// While a pairing is in progress: the verification key both sides show
    /// (kdeconnectd's `verificationKey`, 8 hex digits); empty otherwise.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A pairing in progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pairing {
    #[default]
    None,
    /// We asked; the phone has not answered yet.
    Requested,
    /// The phone asks: accept or reject.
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

/// A command the phone offers (KDE Connect's "Run command" on the phone).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub key: String,
    pub name: String,
    pub command: String,
}

/// The actions a device takes now; each needs its plugin loaded, which
/// kdeconnectd does only while it is paired and reachable.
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
}

impl ConnectState {
    /// The device `query` names: its id, its name (any case) or the start of
    /// either when only one fits. Empty: `default` (the config's), else the
    /// one paired device in reach, else the one paired device.
    pub fn find(&self, query: &str, default: Option<&str>) -> Result<&Device, String> {
        let query = query.trim();
        if query.is_empty() {
            if let Some(d) = default.filter(|d| !d.trim().is_empty()) {
                return self.find(d, None);
            }
            return self.only_paired();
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

    fn only_paired(&self) -> Result<&Device, String> {
        let paired = || self.devices.iter().filter(|d| d.paired);
        let reach: Vec<&Device> = paired().filter(|d| d.reachable).collect();
        if let [d] = reach.as_slice() {
            return Ok(d);
        }
        let all: Vec<&Device> = paired().collect();
        match all.as_slice() {
            [d] => Ok(d),
            [] => Err("no paired device (pair your phone in the KDE Connect app)".into()),
            _ => Err(format!(
                "several paired devices, name one: {}",
                names(all.iter().copied())
            )),
        }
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

    #[test]
    fn finds_by_id_name_and_unique_start() {
        let s = ConnectState {
            available: true,
            devices: vec![
                dev("a1", "Pixel", true, true),
                dev("b2", "Tablet", true, false),
                dev("b3", "Tab old", false, false),
            ],
        };
        assert_eq!(s.find("a1", None).unwrap().name, "Pixel");
        assert_eq!(s.find("pixel", None).unwrap().id, "a1");
        assert_eq!(s.find("Pix", None).unwrap().id, "a1");
        assert!(s.find("tab", None).unwrap_err().contains("several"));
        assert_eq!(s.find("tablet", None).unwrap().id, "b2");
        assert!(s.find("nope", None).unwrap_err().contains("no device"));
    }

    #[test]
    fn empty_takes_the_default_then_the_one_paired_in_reach() {
        let mut s = ConnectState {
            available: true,
            devices: vec![
                dev("a1", "Pixel", true, true),
                dev("b2", "Tablet", true, false),
            ],
        };
        assert_eq!(s.find("", None).unwrap().id, "a1");
        assert_eq!(s.find("", Some("tablet")).unwrap().id, "b2");
        s.devices[0].reachable = false;
        assert!(s.find("", None).unwrap_err().contains("several paired"));
        s.devices.remove(1);
        assert_eq!(s.find(" ", None).unwrap().id, "a1", "the one paired");
        s.devices[0].paired = false;
        assert!(s.find("", None).unwrap_err().contains("no paired"));
    }
}
