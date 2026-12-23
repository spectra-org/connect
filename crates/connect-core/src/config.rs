//! The connect config: connect.toml's keys, or the `[connect]` table of Spectra's
//! config.toml (`file` says which). Pairing and the devices' own settings stay
//! in KDE Connect.

pub mod file;
mod shell;

use anyhow::bail;
use serde::{Deserialize, Serialize};

pub use file::{Source, load, source};
pub use shell::{Away, Bar, BarLook, Menu};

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

/// The window's title bar and buttons.
#[derive(
    Deserialize, Serialize, schemars::JsonSchema, Debug, Clone, Copy, PartialEq, Eq, Default,
)]
#[serde(rename_all = "snake_case")]
pub enum Decorations {
    /// The window's own minimize, maximize and close in its header on a
    /// floating desktop (KDE, GNOME) and nothing on a tiling one
    /// (Hyprland, sway, niri, river).
    #[default]
    Auto,
    /// Always the window's own buttons (no desktop title bar).
    App,
    /// The desktop's title bar.
    System,
    /// Neither (the header still moves the window, the edges resize).
    None,
}

impl Decorations {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::App => "app",
            Self::System => "system",
            Self::None => "none",
        }
    }
}

/// `[window]`: the window.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Window {
    /// The window's title bar and buttons (`auto`: its own buttons on a
    /// floating desktop, none on a tiling one).
    pub decorations: Decorations,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Use the connect app (on where it is installed unless set).
    pub enable: bool,
    /// Whether `enable` was in the file (read, never written).
    #[serde(skip)]
    #[schemars(skip)]
    pub enable_set: bool,
    /// Optional: a fixed order of the paired devices in Spectra's menu, the
    /// window and the lock, instead of the runtime one (the main device picked
    /// in the window or with `spectra-connect main`, then the most recently in
    /// reach, then by name). Names (any case) or ids, `"*"` the rest by name;
    /// a paired device none of them names is left out. While it names a
    /// device, no main device can be picked. A command without a device goes
    /// to the first one in reach in the order.
    pub devices: Vec<String>,
    pub sms: Sms,
    /// `[window]`: the window.
    pub window: Window,
    /// `[menu]`: Spectra's connect menu (the bar entry's popout).
    pub menu: Menu,
    /// `[bar]`: Spectra's connect bar entry.
    pub bar: Bar,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enable: false,
            enable_set: false,
            devices: crate::model::order::all(),
            sms: Sms::default(),
            window: Window::default(),
            menu: Menu::default(),
            bar: Bar::default(),
        }
    }
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        if !(1..=500).contains(&self.sms.messages) {
            bail!("connect: sms.messages must be 1-500");
        }
        if !(1..=20).contains(&self.menu.max_rows) {
            bail!("connect: menu.max_rows must be 1-20");
        }
        if self.devices.iter().any(|d| d.trim().is_empty()) {
            bail!("connect: devices: an empty name");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_file_and_spectra_table() {
        let c = file::parse_connect_toml(
            "devices = [\"Pixel\", \"*\"]\n[sms]\nmessages = 50\n[menu]\naway = \"hide\"\nmax_rows = 4\n[bar]\nlook = \"main\"\n",
        )
        .unwrap();
        assert!(c.enable && c.enable_set);
        assert_eq!(c.devices, ["Pixel", "*"]);
        assert_eq!(c.sms.messages, 50);
        assert_eq!((c.menu.away, c.menu.max_rows), (Away::Hide, 4));
        assert_eq!(c.bar.look, BarLook::Main);
        let c = file::parse_spectra_toml("[connect.sms]\nmessages = 30\n").unwrap();
        assert!(!c.enable && !c.enable_set);
        assert_eq!(c.devices, ["*"]);
        assert_eq!((c.menu.away, c.menu.max_rows), (Away::Show, 6));
        assert_eq!(c.bar.look, BarLook::Devices);
    }

    #[test]
    fn the_window_decorations_default_to_auto() {
        assert_eq!(
            file::parse_connect_toml("").unwrap().window.decorations,
            Decorations::Auto
        );
        let c = file::parse_connect_toml("[window]\ndecorations = \"system\"\n").unwrap();
        assert_eq!(c.window.decorations, Decorations::System);
        assert!(file::parse_connect_toml("[window]\ndecorations = \"both\"\n").is_err());
    }

    #[test]
    fn bad_values_are_refused() {
        let e = |t: &str| format!("{:#}", file::parse_connect_toml(t).unwrap_err());
        assert!(e("[sms]\nmessages = 0\n").contains("1-500"));
        assert!(e("[menu]\nmax_rows = 0\n").contains("1-20"));
        assert!(e("devices = [\" \"]\n").contains("empty"));
        assert!(
            e("device = \"Pixel\"\n").contains("device"),
            "the old key is gone"
        );
        assert!(e("nope = 1\n").starts_with("connect: "));
    }
}
