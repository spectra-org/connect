//! KDE Connect's plugins by id (`kdeconnect_ping`, …): what a device offers
//! (`supportedPlugins`), the window's Settings switches, and the
//! notifications a device forwarded.

use serde::{Deserialize, Serialize};

use super::Can;

/// The plugins the window names, in the order it lists them, with their
/// names in words. Others show by their id.
pub const NAMES: &[(&str, &str)] = &[
    ("kdeconnect_battery", "Battery"),
    ("kdeconnect_clipboard", "Clipboard"),
    ("kdeconnect_notifications", "Notifications"),
    ("kdeconnect_sms", "SMS"),
    ("kdeconnect_share", "Share"),
    ("kdeconnect_ping", "Ping"),
    ("kdeconnect_findmyphone", "Find my phone"),
    ("kdeconnect_sftp", "Browse files (SFTP)"),
    ("kdeconnect_remotecommands", "Run commands"),
    ("kdeconnect_runcommand", "Commands from here"),
    ("kdeconnect_connectivity_report", "Mobile network"),
    ("kdeconnect_contacts", "Contacts"),
    ("kdeconnect_telephony", "Calls"),
    ("kdeconnect_mpriscontrol", "Media control"),
    ("kdeconnect_mprisremote", "Media remote"),
    ("kdeconnect_mousepad", "Remote input"),
    ("kdeconnect_remotekeyboard", "Remote keyboard"),
    ("kdeconnect_presenter", "Presenter"),
    ("kdeconnect_lockdevice", "Lock"),
    ("kdeconnect_pausemusic", "Pause media on calls"),
    ("kdeconnect_systemvolume", "System volume"),
    ("kdeconnect_screensaver_inhibit", "Keep the screen on"),
    ("kdeconnect_virtualmonitor", "Virtual monitor"),
    ("kdeconnect_mmtelephony", "Modem calls"),
    ("kdeconnect_sendnotifications", "Send notifications"),
    ("kdeconnect_digitizer", "Drawing tablet"),
    ("kdeconnect_shareinputdevices", "Share keyboard and mouse"),
    (
        "kdeconnect_shareinputdevicesremote",
        "Remote keyboard and mouse",
    ),
    ("kdeconnect_findthisdevice", "Find this device"),
    ("kdeconnect_remotecontrol", "Remote control"),
    ("kdeconnect_remotesystemvolume", "Remote volume"),
];

/// A plugin's name in words.
pub fn name(id: &str) -> String {
    NAMES
        .iter()
        .find(|(i, _)| *i == id)
        .map(|(_, n)| (*n).to_owned())
        .unwrap_or_else(|| {
            id.strip_prefix("kdeconnect_")
                .unwrap_or(id)
                .replace('_', " ")
        })
}

/// Where a plugin sorts: `NAMES`' order, the rest after by id.
fn rank(id: &str) -> usize {
    NAMES
        .iter()
        .position(|(i, _)| *i == id)
        .unwrap_or(NAMES.len())
}

impl Can {
    /// What a device with these plugins does.
    pub fn of(plugins: &[String]) -> Can {
        let has = |p: &str| plugins.iter().any(|l| l == p);
        Can {
            ping: has("kdeconnect_ping"),
            ring: has("kdeconnect_findmyphone"),
            share: has("kdeconnect_share"),
            sms: has("kdeconnect_sms"),
            commands: has("kdeconnect_remotecommands"),
            browse: has("kdeconnect_sftp"),
            notifications: has("kdeconnect_notifications"),
        }
    }
}

/// One of a device's plugins (`plugins`' answer).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginState {
    /// kdeconnectd's id (`kdeconnect_ping`).
    pub id: String,
    /// In words (`Ping`).
    pub name: String,
    /// On in kdeconnectd's config for this device.
    pub enabled: bool,
    /// Loaded now (on, paired and in reach).
    pub loaded: bool,
}

impl PluginState {
    /// Sorted for the window: `NAMES`' order, then by id.
    pub fn sort(list: &mut [PluginState]) {
        list.sort_by(|a, b| (rank(&a.id), &a.id).cmp(&(rank(&b.id), &b.id)));
    }
}

/// A notification the device forwarded that kdeconnectd still holds (its
/// notifications plugin's `activeNotifications`). Not for a host.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notification {
    /// kdeconnectd's public id.
    pub id: String,
    pub app: String,
    pub title: String,
    pub text: String,
    /// Can be answered from here (a reply id).
    #[serde(default)]
    pub replyable: bool,
    #[serde(default)]
    pub dismissable: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_order() {
        assert_eq!(name("kdeconnect_sftp"), "Browse files (SFTP)");
        assert_eq!(name("kdeconnect_new_thing"), "new thing");
        let mut l: Vec<PluginState> = ["kdeconnect_zzz", "kdeconnect_ping", "kdeconnect_battery"]
            .iter()
            .map(|i| PluginState {
                id: (*i).into(),
                ..Default::default()
            })
            .collect();
        PluginState::sort(&mut l);
        let ids: Vec<&str> = l.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            ["kdeconnect_battery", "kdeconnect_ping", "kdeconnect_zzz"]
        );
        let c = Can::of(&["kdeconnect_sms".into(), "kdeconnect_findmyphone".into()]);
        assert!(c.sms && c.ring && !c.ping);
    }
}
