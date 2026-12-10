//! A fake kdeconnectd for the tests: the daemon, devices, their plugins and
//! the conversations adaptor on a bus of the test's own (never the session
//! bus). Tests change its world and it sends kdeconnectd's signals.

mod ifaces;
mod notify;
pub mod portal;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use zbus::{Connection, Type};

use crate::kdeconnect::sms::{InVariant, RawMessage};
use crate::kdeconnect::{DAEMON_PATH, NAME, device_path, iface, plugin, plugin_path};

/// One device as the fake knows it.
#[derive(Clone, Debug)]
pub struct FakeDevice {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub reachable: bool,
    pub paired: bool,
    /// We asked to pair.
    pub requested: bool,
    /// The phone asks to pair.
    pub by_peer: bool,
    pub plugins: Vec<String>,
    /// -1: not told.
    pub charge: i32,
    pub charging: bool,
    /// Type and strength (-1: none).
    pub network: (String, i32),
    /// remotecommands' JSON.
    pub commands: Vec<u8>,
    /// Every message on the phone.
    pub phone: Vec<RawMessage>,
    /// sshfs runs (the SFTP plugin).
    pub mounted: bool,
    /// A mount fails with this.
    pub mount_fails: Option<String>,
    pub mount_error: String,
    /// kdeconnectd's verification key (from both certificates).
    pub key: String,
    /// Plugins turned off in its plugin config.
    pub disabled: Vec<String>,
    /// Forwarded notifications kdeconnectd holds: id, app, title, text.
    pub notifications: Vec<[String; 4]>,
}

impl FakeDevice {
    /// A paired phone in reach with every plugin.
    pub fn phone(id: &str, name: &str) -> FakeDevice {
        let all = [
            plugin::BATTERY,
            plugin::NETWORK,
            plugin::PING,
            plugin::FIND,
            plugin::SHARE,
            plugin::COMMANDS,
            plugin::SMS,
            plugin::SFTP,
            plugin::NOTIFICATIONS,
        ];
        FakeDevice {
            id: id.into(),
            name: name.into(),
            kind: "phone".into(),
            reachable: true,
            paired: true,
            requested: false,
            by_peer: false,
            plugins: all.iter().map(|p| p.0.to_owned()).collect(),
            charge: 80,
            charging: false,
            network: ("LTE".into(), 3),
            commands: br#"{"k1":{"name":"Lock","command":"lock"}}"#.to_vec(),
            phone: Vec::new(),
            mounted: false,
            mount_fails: None,
            mount_error: String::new(),
            key: "4F2A91C7".into(),
            disabled: Vec::new(),
            notifications: Vec::new(),
        }
    }

    /// PairState: NotPaired, Requested, RequestedByPeer, Paired.
    fn pair_state(&self) -> i32 {
        if self.paired {
            3
        } else if self.by_peer {
            2
        } else if self.requested {
            1
        } else {
            0
        }
    }
}

#[derive(Default)]
pub struct World {
    pub devices: BTreeMap<String, FakeDevice>,
    /// kdeconnectd's conversations cache, per device.
    pub cache: BTreeMap<String, Vec<RawMessage>>,
    pub calls: Vec<String>,
}

impl World {
    fn call(&mut self, what: String) {
        self.calls.push(what);
    }
}

pub type Shared = Arc<Mutex<World>>;

pub struct Fake {
    pub conn: Connection,
    pub world: Shared,
}

async fn emit<B: Serialize + Type>(
    conn: &Connection,
    path: &str,
    iface: &str,
    name: &str,
    body: &B,
) {
    conn.emit_signal(None::<&str>, path, iface, name, body)
        .await
        .expect("fake: signal");
}

/// A message reaches kdeconnectd's cache: conversationCreated for a new
/// conversation, conversationUpdated for a newer message.
async fn learn(world: &Shared, conn: &Connection, id: &str, m: RawMessage) {
    let member = {
        let mut w = world.lock().unwrap();
        let cache = w.cache.entry(id.to_owned()).or_default();
        let new = !cache.iter().any(|c| c.6 == m.6);
        let newest = cache.iter().filter(|c| c.6 == m.6).all(|c| c.3 <= m.3);
        if cache.iter().any(|c| c.6 == m.6 && c.7 == m.7) {
            return;
        }
        cache.push(m.clone());
        if new {
            "conversationCreated"
        } else if newest {
            "conversationUpdated"
        } else {
            return;
        }
    };
    let p = device_path(id);
    emit(conn, &p, iface::CONVERSATIONS, member, &(InVariant(m),)).await;
}

impl Fake {
    /// kdeconnectd with no devices, on the bus at `address`.
    pub async fn start(address: &str) -> Fake {
        let world = Shared::default();
        let conn = zbus::connection::Builder::address(address)
            .serve_at(DAEMON_PATH, ifaces::Daemon(world.clone()))
            .name(NAME)
            .build()
            .await
            .expect("fake: bus");
        Fake { conn, world }
    }

    pub async fn add(&self, d: FakeDevice) {
        let id = d.id.clone();
        let w = self.world.clone();
        let s = self.conn.object_server();
        let dp = device_path(&id);
        let has = |p: (&str, &str)| d.plugins.iter().any(|x| x == p.0);
        let sftp = has(plugin::SFTP);
        let notes = has(plugin::NOTIFICATIONS);
        let note_ids: Vec<String> = d.notifications.iter().map(|n| n[0].clone()).collect();
        let (bat, net, ping, find, share, cmds) = (
            has(plugin::BATTERY),
            has(plugin::NETWORK),
            has(plugin::PING),
            has(plugin::FIND),
            has(plugin::SHARE),
            has(plugin::COMMANDS),
        );
        self.world.lock().unwrap().devices.insert(id.clone(), d);
        let a = || ifaces::Actions(w.clone(), id.clone());
        s.at(dp.as_str(), ifaces::Device(w.clone(), id.clone()))
            .await
            .unwrap();
        s.at(dp.as_str(), ifaces::Conversations(w.clone(), id.clone()))
            .await
            .unwrap();
        if bat {
            s.at(
                plugin_path(&id, plugin::BATTERY),
                ifaces::Battery(w.clone(), id.clone()),
            )
            .await
            .unwrap();
        }
        if net {
            s.at(
                plugin_path(&id, plugin::NETWORK),
                ifaces::Network(w.clone(), id.clone()),
            )
            .await
            .unwrap();
        }
        if ping {
            s.at(plugin_path(&id, plugin::PING), a()).await.unwrap();
        }
        if find {
            s.at(plugin_path(&id, plugin::FIND), ifaces::Find(a()))
                .await
                .unwrap();
        }
        if share {
            s.at(plugin_path(&id, plugin::SHARE), ifaces::Share(a()))
                .await
                .unwrap();
        }
        if sftp {
            s.at(
                plugin_path(&id, plugin::SFTP),
                ifaces::Sftp(w.clone(), id.clone()),
            )
            .await
            .unwrap();
        }
        if cmds {
            s.at(plugin_path(&id, plugin::COMMANDS), ifaces::Commands(a()))
                .await
                .unwrap();
        }
        if notes {
            let base = plugin_path(&id, plugin::NOTIFICATIONS);
            s.at(base.as_str(), notify::Notifications(w.clone(), id.clone()))
                .await
                .unwrap();
            for n in note_ids {
                s.at(
                    format!("{base}/{n}"),
                    notify::Notification(w.clone(), id.clone(), n),
                )
                .await
                .unwrap();
            }
        }
        emit(
            &self.conn,
            DAEMON_PATH,
            iface::DAEMON,
            "deviceAdded",
            &(id.as_str(),),
        )
        .await;
        emit(
            &self.conn,
            DAEMON_PATH,
            iface::DAEMON,
            "deviceListChanged",
            &(),
        )
        .await;
    }

    fn with(&self, id: &str, f: impl FnOnce(&mut FakeDevice)) {
        f(self.world.lock().unwrap().devices.get_mut(id).unwrap());
    }

    pub async fn battery(&self, id: &str, charge: i32, charging: bool) {
        self.with(id, |d| (d.charge, d.charging) = (charge, charging));
        let p = plugin_path(id, plugin::BATTERY);
        emit(
            &self.conn,
            &p,
            iface::BATTERY,
            "refreshed",
            &(charging, charge),
        )
        .await;
    }

    pub async fn reachable(&self, id: &str, reachable: bool) {
        self.with(id, |d| d.reachable = reachable);
        let p = device_path(id);
        emit(
            &self.conn,
            &p,
            iface::DEVICE,
            "reachableChanged",
            &(reachable,),
        )
        .await;
        let a = (id, reachable);
        emit(
            &self.conn,
            DAEMON_PATH,
            iface::DAEMON,
            "deviceVisibilityChanged",
            &a,
        )
        .await;
    }

    /// The phone asks to pair.
    pub async fn pair_request(&self, id: &str) {
        self.with(id, |d| (d.paired, d.by_peer) = (false, true));
        let p = device_path(id);
        emit(&self.conn, &p, iface::DEVICE, "pairStateChanged", &(2i32,)).await;
        emit(
            &self.conn,
            DAEMON_PATH,
            iface::DAEMON,
            "pairingRequestsChanged",
            &(),
        )
        .await;
    }

    /// A message on the phone, known to kdeconnectd at once when `told`
    /// (a new SMS), else only once asked for.
    pub async fn sms(&self, id: &str, m: RawMessage, told: bool) {
        self.with(id, |d| d.phone.push(m.clone()));
        if told {
            learn(&self.world, &self.conn, id, m).await;
        }
    }

    /// The phone sent something (a `file://` URL once the file is in, or a link).
    pub async fn received(&self, id: &str, url: &str) {
        let p = plugin_path(id, plugin::SHARE);
        emit(&self.conn, &p, iface::SHARE, "shareReceived", &(url,)).await;
    }

    pub fn with_device(&self, id: &str, f: impl FnOnce(&mut FakeDevice)) {
        self.with(id, f);
    }

    pub fn calls(&self) -> Vec<String> {
        self.world.lock().unwrap().calls.clone()
    }
}

/// A text message: thread, uid, date (ms), body, from or to `addr`.
pub fn text(
    thread: i64,
    uid: i32,
    date: i64,
    body: &str,
    addr: &str,
    incoming: bool,
) -> RawMessage {
    let kind = if incoming { 1 } else { 2 };
    RawMessage(
        1,
        body.into(),
        vec![(addr.into(),)],
        date,
        kind,
        1,
        thread,
        uid,
        -1,
        Vec::new(),
    )
}
