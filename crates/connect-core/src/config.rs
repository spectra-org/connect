//! The connect config: connect.toml's keys, or the `[connect]` table of Spectra's
//! config.toml (`file` says which). Pairing and the phone's own settings stay
//! in KDE Connect.

pub mod file;

use anyhow::bail;
use serde::{Deserialize, Serialize};

pub use file::{Source, load, source};

/// `[sms]`: the conversations.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Sms {
    /// How many messages of a conversation are asked of the phone at once
    /// (more come when you scroll back).
    #[schemars(range(min = 1, max = 500))]
    pub messages: u32,
}

impl Default for Sms {
    fn default() -> Self {
        Self { messages: 30 }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Use the connect app (on where it is installed unless set).
    pub enable: bool,
    /// Whether `enable` was in the file (read, never written).
    #[serde(skip)]
    #[schemars(skip)]
    pub enable_set: bool,
    /// The device a command goes to when none is named: its name or id.
    /// Empty: the one paired device in reach.
    pub device: String,
    pub sms: Sms,
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        if !(1..=500).contains(&self.sms.messages) {
            bail!("connect: sms.messages must be 1-500");
        }
        Ok(())
    }

    /// The default device, `None` when unset.
    pub fn default_device(&self) -> Option<&str> {
        Some(self.device.trim()).filter(|d| !d.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_file_and_spectra_table() {
        let c = file::parse_connect_toml("device = \"Pixel\"\n[sms]\nmessages = 50\n").unwrap();
        assert!(c.enable && c.enable_set);
        assert_eq!(c.default_device(), Some("Pixel"));
        assert_eq!(c.sms.messages, 50);
        let c = file::parse_spectra_toml("[connect]\ndevice = \" \"\n").unwrap();
        assert!(!c.enable && !c.enable_set);
        assert_eq!(c.default_device(), None);
        assert_eq!(c.sms.messages, 30);
    }

    #[test]
    fn bad_values_are_refused() {
        let e = format!(
            "{:#}",
            file::parse_connect_toml("[sms]\nmessages = 0\n").unwrap_err()
        );
        assert!(e.contains("1-500"), "{e}");
        let e = format!("{:#}", file::parse_connect_toml("nope = 1\n").unwrap_err());
        assert!(e.starts_with("connect: "), "{e}");
    }
}
