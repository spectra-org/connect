//! The kdeconnectd adapter: its D-Bus interface as KDE Connect 26.08
//! exports it (core/daemon.h, core/device.h, the plugins' headers), read into
//! spectra-connect-core's model. Not a stable public API: a new KDE Connect is
//! checked against `fake`, which copies these names and signatures. Used by
//! the connect service and by Files when no connect service runs (179).

mod actions;
#[cfg(feature = "fake")]
pub mod fake;
mod manage;
mod read;
pub mod sms;
pub mod storage;
pub mod watch;

use std::collections::HashMap;

/// The model the adapter reads into (devices, storage, messages).
pub use spectra_connect_core::model;

use serde::Serialize;
use serde::de::DeserializeOwned;
use zbus::{Connection, OwnedVariant, Type};

/// kdeconnectd's bus name.
pub const NAME: &str = "org.kde.kdeconnect";
pub const DAEMON_PATH: &str = "/modules/kdeconnect";

/// The interfaces (Q_CLASSINFO "D-Bus Interface").
pub mod iface {
    pub const DAEMON: &str = "org.kde.kdeconnect.daemon";
    pub const DEVICE: &str = "org.kde.kdeconnect.device";
    pub const BATTERY: &str = "org.kde.kdeconnect.device.battery";
    pub const NETWORK: &str = "org.kde.kdeconnect.device.connectivity_report";
    pub const PING: &str = "org.kde.kdeconnect.device.ping";
    pub const FIND: &str = "org.kde.kdeconnect.device.findmyphone";
    pub const SHARE: &str = "org.kde.kdeconnect.device.share";
    pub const COMMANDS: &str = "org.kde.kdeconnect.device.remotecommands";
    pub const SFTP: &str = "org.kde.kdeconnect.device.sftp";
    /// An adaptor on the device's own path (not the sms plugin's).
    pub const CONVERSATIONS: &str = "org.kde.kdeconnect.device.conversations";
    pub const NOTIFICATIONS: &str = "org.kde.kdeconnect.device.notifications";
    /// One forwarded notification, under the plugin's path.
    pub const NOTIFICATION: &str = "org.kde.kdeconnect.device.notifications.notification";
}

/// The plugins (`loadedPlugins`) and the last part of their object paths.
pub mod plugin {
    pub const BATTERY: (&str, &str) = ("kdeconnect_battery", "battery");
    pub const NETWORK: (&str, &str) = ("kdeconnect_connectivity_report", "connectivity_report");
    pub const PING: (&str, &str) = ("kdeconnect_ping", "ping");
    pub const FIND: (&str, &str) = ("kdeconnect_findmyphone", "findmyphone");
    pub const SHARE: (&str, &str) = ("kdeconnect_share", "share");
    pub const COMMANDS: (&str, &str) = ("kdeconnect_remotecommands", "remotecommands");
    pub const SMS: (&str, &str) = ("kdeconnect_sms", "sms");
    pub const SFTP: (&str, &str) = ("kdeconnect_sftp", "sftp");
    pub const NOTIFICATIONS: (&str, &str) = ("kdeconnect_notifications", "notifications");
}

pub fn device_path(id: &str) -> String {
    format!("{DAEMON_PATH}/devices/{id}")
}

pub fn plugin_path(id: &str, plugin: (&str, &str)) -> String {
    format!("{DAEMON_PATH}/devices/{id}/{}", plugin.1)
}

/// The device a path under `devices/` belongs to.
pub fn device_of(path: &str) -> Option<&str> {
    let rest = path.strip_prefix(DAEMON_PATH)?.strip_prefix("/devices/")?;
    rest.split('/').next().filter(|s| !s.is_empty())
}

/// A connection to the bus kdeconnectd is on.
#[derive(Clone)]
pub struct Kdc {
    conn: Connection,
}

pub type Props = HashMap<String, OwnedVariant>;

impl Kdc {
    /// The session bus (`DBUS_SESSION_BUS_ADDRESS`).
    pub async fn session() -> zbus::Result<Kdc> {
        Ok(Kdc {
            conn: Connection::session().await?,
        })
    }

    /// A bus by address (tests: a private bus).
    pub async fn at(address: &str) -> zbus::Result<Kdc> {
        let conn = zbus::connection::Builder::address(address).build().await?;
        Ok(Kdc { conn })
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Whether kdeconnectd owns its name; asked first, so nothing here
    /// starts it by D-Bus activation just by looking.
    pub async fn running(&self) -> bool {
        let r = self
            .conn
            .call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "NameHasOwner",
                &(NAME,),
            )
            .await;
        r.ok()
            .and_then(|m| m.body().deserialize::<bool>().ok())
            .unwrap_or(false)
    }

    async fn call<B, R>(&self, path: &str, iface: &str, method: &str, body: &B) -> zbus::Result<R>
    where
        B: Serialize + Type,
        R: DeserializeOwned + Type,
    {
        let m = self
            .conn
            .call_method(Some(NAME), path, Some(iface), method, body)
            .await?;
        m.body().deserialize()
    }

    /// A method without an answer.
    async fn send<B: Serialize + Type>(
        &self,
        path: &str,
        iface: &str,
        method: &str,
        body: &B,
    ) -> zbus::Result<()> {
        self.conn
            .call_method(Some(NAME), path, Some(iface), method, body)
            .await
            .map(drop)
    }

    /// Every property of `iface` at `path`. Qt sends no PropertiesChanged for
    /// these, so nothing is cached: each read asks.
    async fn props(&self, path: &str, iface: &str) -> zbus::Result<Props> {
        self.call(path, "org.freedesktop.DBus.Properties", "GetAll", &(iface,))
            .await
    }
}

/// A property as `T`, `None` when missing or of another type.
fn prop<T: TryFrom<OwnedVariant>>(p: &Props, key: &str) -> Option<T> {
    T::try_from(p.get(key)?.try_clone().ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(device_path("a_1"), "/modules/kdeconnect/devices/a_1");
        assert_eq!(
            plugin_path("a_1", plugin::NETWORK),
            "/modules/kdeconnect/devices/a_1/connectivity_report"
        );
        assert_eq!(
            device_of("/modules/kdeconnect/devices/a_1/battery"),
            Some("a_1")
        );
        assert_eq!(device_of("/modules/kdeconnect/devices/a_1"), Some("a_1"));
        assert_eq!(device_of("/modules/kdeconnect"), None);
    }
}
