//! The fake's objects: the names, paths and signatures of KDE Connect 26.08's
//! (see `kdeconnect`). Each reads the shared world on every call.

use zbus::{Connection, OwnedVariant, interface};

use super::{Shared, emit};
use crate::kdeconnect::sms::{Address, InVariant};
use crate::kdeconnect::{device_path, iface};

pub struct Daemon(pub Shared);

#[interface(name = "org.kde.kdeconnect.daemon")]
impl Daemon {
    #[zbus(name = "devices")]
    fn devices(&self, only_reachable: bool, only_paired: bool) -> Vec<String> {
        let w = self.0.lock().unwrap();
        w.devices
            .values()
            .filter(|d| (!only_reachable || d.reachable) && (!only_paired || d.paired))
            .map(|d| d.id.clone())
            .collect()
    }

    #[zbus(name = "forceOnNetworkChange")]
    fn force_on_network_change(&self) {
        self.0.lock().unwrap().call("refresh".into());
    }

    #[zbus(property, name = "pairingRequests")]
    fn pairing_requests(&self) -> Vec<String> {
        let w = self.0.lock().unwrap();
        w.devices
            .values()
            .filter(|d| d.by_peer)
            .map(|d| d.id.clone())
            .collect()
    }
}

pub struct Device(pub Shared, pub String);

impl Device {
    fn get<T>(&self, f: impl FnOnce(&super::FakeDevice) -> T) -> T {
        f(&self.0.lock().unwrap().devices[&self.1])
    }

    async fn pair_state(&self, conn: &Connection, f: impl FnOnce(&mut super::FakeDevice)) {
        let state = {
            let mut w = self.0.lock().unwrap();
            let d = w.devices.get_mut(&self.1).unwrap();
            f(d);
            d.pair_state()
        };
        let p = device_path(&self.1);
        emit(conn, &p, iface::DEVICE, "pairStateChanged", &(state,)).await;
        emit(
            conn,
            crate::kdeconnect::DAEMON_PATH,
            iface::DAEMON,
            "pairingRequestsChanged",
            &(),
        )
        .await;
    }
}

#[interface(name = "org.kde.kdeconnect.device")]
impl Device {
    #[zbus(property, name = "name")]
    fn name(&self) -> String {
        self.get(|d| d.name.clone())
    }

    #[zbus(property, name = "type")]
    fn kind(&self) -> String {
        self.get(|d| d.kind.clone())
    }

    #[zbus(property, name = "isReachable")]
    fn is_reachable(&self) -> bool {
        self.get(|d| d.reachable)
    }

    #[zbus(property, name = "isPaired")]
    fn is_paired(&self) -> bool {
        self.get(|d| d.paired)
    }

    #[zbus(property, name = "isPairRequested")]
    fn is_pair_requested(&self) -> bool {
        self.get(|d| d.requested)
    }

    #[zbus(property, name = "isPairRequestedByPeer")]
    fn is_pair_requested_by_peer(&self) -> bool {
        self.get(|d| d.by_peer)
    }

    #[zbus(property, name = "verificationKey")]
    fn verification_key(&self) -> String {
        self.get(|d| d.key.clone())
    }

    #[zbus(property, name = "pairState")]
    fn pair_state_prop(&self) -> i32 {
        self.get(|d| d.pair_state())
    }

    /// Known once it said hello (in reach); a device kdeconnectd loaded from
    /// its trusted list has no capabilities until then.
    #[zbus(property, name = "supportedPlugins")]
    fn supported_plugins(&self) -> Vec<String> {
        self.get(|d| {
            if d.reachable {
                d.plugins.clone()
            } else {
                Vec::new()
            }
        })
    }

    #[zbus(name = "isPluginEnabled")]
    fn is_plugin_enabled(&self, plugin: String) -> bool {
        self.get(|d| !d.disabled.contains(&plugin))
    }

    #[zbus(name = "setPluginEnabled")]
    async fn set_plugin_enabled(
        &self,
        #[zbus(connection)] conn: &Connection,
        plugin: String,
        enabled: bool,
    ) {
        {
            let mut w = self.0.lock().unwrap();
            w.call(format!("plugin {} {plugin} {enabled}", self.1));
            let d = w.devices.get_mut(&self.1).unwrap();
            d.disabled.retain(|p| p != &plugin);
            if !enabled {
                d.disabled.push(plugin);
            }
        }
        let p = device_path(&self.1);
        emit(conn, &p, iface::DEVICE, "pluginsChanged", &()).await;
    }

    /// Plugins load only while paired and in reach, as in kdeconnectd.
    #[zbus(name = "loadedPlugins")]
    fn loaded_plugins(&self) -> Vec<String> {
        self.get(|d| {
            if d.paired && d.reachable {
                let on = |p: &&String| !d.disabled.contains(p);
                d.plugins.iter().filter(on).cloned().collect()
            } else {
                Vec::new()
            }
        })
    }

    #[zbus(name = "acceptPairing")]
    async fn accept_pairing(&self, #[zbus(connection)] conn: &Connection) {
        self.0.lock().unwrap().call(format!("accept {}", self.1));
        self.pair_state(conn, |d| {
            if d.by_peer {
                d.by_peer = false;
                d.paired = true;
            }
        })
        .await;
    }

    #[zbus(name = "cancelPairing")]
    async fn cancel_pairing(&self, #[zbus(connection)] conn: &Connection) {
        self.0.lock().unwrap().call(format!("reject {}", self.1));
        self.pair_state(conn, |d| {
            d.by_peer = false;
            d.requested = false;
        })
        .await;
    }

    #[zbus(name = "requestPairing")]
    async fn request_pairing(&self, #[zbus(connection)] conn: &Connection) {
        self.0.lock().unwrap().call(format!("pair {}", self.1));
        self.pair_state(conn, |d| d.requested = !d.paired).await;
    }

    #[zbus(name = "unpair")]
    async fn unpair(&self, #[zbus(connection)] conn: &Connection) {
        self.0.lock().unwrap().call(format!("unpair {}", self.1));
        self.pair_state(conn, |d| d.paired = false).await;
    }
}

/// The adaptor on the device's path; its cache fills from the phone's
/// messages only once asked, as kdeconnectd's.
pub struct Conversations(pub Shared, pub String);

#[interface(name = "org.kde.kdeconnect.device.conversations")]
impl Conversations {
    #[zbus(name = "activeConversations")]
    fn active_conversations(&self) -> Vec<InVariant> {
        let w = self.0.lock().unwrap();
        let mut newest: std::collections::BTreeMap<i64, InVariant> = Default::default();
        for m in w.cache.get(&self.1).into_iter().flatten() {
            let keep = newest.get(&m.6).is_some_and(|n| n.0.3 >= m.3);
            if !keep {
                newest.insert(m.6, InVariant(m.clone()));
            }
        }
        newest.into_values().collect()
    }

    /// The phone answers with each conversation's newest message.
    #[zbus(name = "requestAllConversationThreads")]
    async fn request_all(&self, #[zbus(connection)] conn: &Connection) {
        let msgs = self.0.lock().unwrap().devices[&self.1].phone.clone();
        let mut newest: std::collections::BTreeMap<i64, _> = Default::default();
        for m in msgs {
            if newest
                .get(&m.6)
                .is_none_or(|n: &crate::kdeconnect::sms::RawMessage| n.3 < m.3)
            {
                newest.insert(m.6, m);
            }
        }
        for m in newest.into_values() {
            super::learn(&self.0, conn, &self.1, m).await;
        }
    }

    /// `start..end` from the newest, each as conversationUpdated.
    #[zbus(name = "requestConversation")]
    async fn request_conversation(
        &self,
        #[zbus(connection)] conn: &Connection,
        thread: i64,
        start: i32,
        end: i32,
    ) {
        let mut msgs: Vec<_> = self.0.lock().unwrap().devices[&self.1]
            .phone
            .iter()
            .filter(|m| m.6 == thread)
            .cloned()
            .collect();
        msgs.sort_by_key(|m| std::cmp::Reverse(m.3));
        let p = device_path(&self.1);
        for m in msgs
            .into_iter()
            .skip(start.max(0) as usize)
            .take((end - start).max(0) as usize)
        {
            self.0
                .lock()
                .unwrap()
                .cache
                .entry(self.1.clone())
                .or_default()
                .push(m.clone());
            emit(
                conn,
                &p,
                iface::CONVERSATIONS,
                "conversationUpdated",
                &(InVariant(m),),
            )
            .await;
        }
    }

    #[zbus(name = "replyToConversation")]
    fn reply_to_conversation(&self, thread: i64, message: String, attachments: Vec<OwnedVariant>) {
        let mut w = self.0.lock().unwrap();
        w.call(format!(
            "reply {} {thread} {message} ({} attachments)",
            self.1,
            attachments.len()
        ));
    }

    #[zbus(name = "sendWithoutConversation")]
    fn send_without_conversation(
        &self,
        addresses: Vec<Address>,
        message: String,
        _attachments: Vec<OwnedVariant>,
    ) {
        let to: Vec<String> = addresses.into_iter().map(|a| a.0.0).collect();
        let mut w = self.0.lock().unwrap();
        w.call(format!("send {} {} {message}", self.1, to.join(",")));
    }
}

pub struct Battery(pub Shared, pub String);

#[interface(name = "org.kde.kdeconnect.device.battery")]
impl Battery {
    #[zbus(property, name = "charge")]
    fn charge(&self) -> i32 {
        self.0.lock().unwrap().devices[&self.1].charge
    }

    #[zbus(property, name = "isCharging")]
    fn is_charging(&self) -> bool {
        self.0.lock().unwrap().devices[&self.1].charging
    }

    #[zbus(property, name = "hasBattery")]
    fn has_battery(&self) -> bool {
        self.0.lock().unwrap().devices[&self.1].charge >= 0
    }
}

pub struct Network(pub Shared, pub String);

#[interface(name = "org.kde.kdeconnect.device.connectivity_report")]
impl Network {
    #[zbus(property, name = "cellularNetworkType")]
    fn kind(&self) -> String {
        self.0.lock().unwrap().devices[&self.1].network.0.clone()
    }

    #[zbus(property, name = "cellularNetworkStrength")]
    fn strength(&self) -> i32 {
        self.0.lock().unwrap().devices[&self.1].network.1
    }
}

/// The action plugins: each call is noted in the world.
pub struct Actions(pub Shared, pub String);

impl Actions {
    fn note(&self, what: String) {
        self.0.lock().unwrap().call(what);
    }
}

#[interface(name = "org.kde.kdeconnect.device.ping")]
impl Actions {
    #[zbus(name = "sendPing")]
    fn send_ping(&self, message: String) {
        self.note(format!("ping {} {message}", self.1));
    }
}

pub struct Find(pub Actions);

#[interface(name = "org.kde.kdeconnect.device.findmyphone")]
impl Find {
    #[zbus(name = "ring")]
    fn ring(&self) {
        self.0.note(format!("ring {}", self.0.1));
    }
}

pub struct Share(pub Actions);

#[interface(name = "org.kde.kdeconnect.device.share")]
impl Share {
    #[zbus(name = "shareUrl")]
    fn share_url(&self, url: String) {
        self.0.note(format!("share {} {url}", self.0.1));
    }

    #[zbus(name = "shareText")]
    fn share_text(&self, text: String) {
        self.0.note(format!("text {} {text}", self.0.1));
    }
}

pub struct Commands(pub Actions);

#[interface(name = "org.kde.kdeconnect.device.remotecommands")]
impl Commands {
    #[zbus(property, name = "commands")]
    fn commands(&self) -> Vec<u8> {
        self.0.0.lock().unwrap().devices[&self.0.1].commands.clone()
    }

    #[zbus(name = "triggerCommand")]
    fn trigger_command(&self, key: String) {
        self.0.note(format!("run {} {key}", self.0.1));
    }
}

/// The SFTP plugin: a mount "succeeds" at once unless the device has a
/// `mount_fails` reason, as sshfs would.
pub struct Sftp(pub Shared, pub String);

impl Sftp {
    fn point(&self) -> String {
        format!("/run/user/test/{}", self.1)
    }

    async fn emit(&self, conn: &Connection, member: &str) {
        let p = crate::kdeconnect::plugin_path(&self.1, crate::kdeconnect::plugin::SFTP);
        emit(conn, &p, iface::SFTP, member, &()).await;
    }
}

#[interface(name = "org.kde.kdeconnect.device.sftp")]
impl Sftp {
    #[zbus(name = "mountAndWait")]
    async fn mount_and_wait(&self, #[zbus(connection)] conn: &Connection) -> bool {
        let ok = {
            let mut w = self.0.lock().unwrap();
            w.call(format!("mount {}", self.1));
            let d = w.devices.get_mut(&self.1).unwrap();
            match d.mount_fails.clone() {
                Some(e) => {
                    d.mount_error = e;
                    false
                }
                None => {
                    d.mounted = true;
                    d.mount_error.clear();
                    true
                }
            }
        };
        self.emit(conn, if ok { "mounted" } else { "unmounted" })
            .await;
        ok
    }

    #[zbus(name = "unmount")]
    async fn unmount(&self, #[zbus(connection)] conn: &Connection) {
        {
            let mut w = self.0.lock().unwrap();
            w.call(format!("unmount {}", self.1));
            w.devices.get_mut(&self.1).unwrap().mounted = false;
        }
        self.emit(conn, "unmounted").await;
    }

    #[zbus(name = "isMounted")]
    fn is_mounted(&self) -> bool {
        self.0.lock().unwrap().devices[&self.1].mounted
    }

    #[zbus(name = "mountPoint")]
    fn mount_point(&self) -> String {
        self.point()
    }

    #[zbus(name = "getMountError")]
    fn get_mount_error(&self) -> String {
        self.0.lock().unwrap().devices[&self.1].mount_error.clone()
    }

    /// As the phone tells after a mount: `{path: name}`; empty before.
    #[zbus(name = "getDirectories")]
    fn get_directories(&self) -> std::collections::HashMap<String, zbus::OwnedVariant> {
        let w = self.0.lock().unwrap();
        if !w.devices[&self.1].mounted {
            return Default::default();
        }
        let p = self.point();
        [
            ("/storage/emulated/0", "Internal storage"),
            ("/storage/0000-0000", "SD card"),
        ]
        .into_iter()
        .map(|(sub, name)| {
            (
                format!("{p}{sub}"),
                zbus::OwnedVariant::try_from(zbus::Variant::from(name)).unwrap(),
            )
        })
        .collect()
    }
}
