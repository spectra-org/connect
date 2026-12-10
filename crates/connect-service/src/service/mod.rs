//! `spectra-connect serve`: one service per session on the socket. It follows
//! kdeconnectd (`follow`), keeps the state and the SMS it saw, and answers
//! its clients (`client`, `commands`).

mod client;
mod commands;
mod contacts;
mod follow;
mod memory;
mod pick;
mod seen;
mod sms_cache;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use spectra_connect_core::Config;
use spectra_connect_core::config;
use spectra_connect_core::model::{ConnectState, Message};
use spectra_connect_core::paths::{self, env};
use spectra_connect_core::protocol::{ServerMsg, VERSION};
use spectra_rt::sync::{broadcast, watch};

use crate::kdeconnect::Kdc;
use memory::Memory;
use sms_cache::SmsCache;

pub struct Opts {
    pub socket: PathBuf,
    /// The bus kdeconnectd is on; `None`: the session bus.
    pub bus: Option<String>,
    /// A fixed config (tests); `None`: read as the user set it, on each use.
    pub config: Option<Config>,
    /// Where KDE Connect keeps the phones' contacts (`kpeoplevcard`).
    pub contacts: Option<PathBuf>,
    /// Where the conversations the window has seen are kept.
    pub seen: Option<PathBuf>,
    /// Where what kdeconnectd forgets of an away device is kept.
    pub memory: Option<PathBuf>,
}

impl Opts {
    /// The user's: `$XDG_DATA_HOME/kpeoplevcard`, the state dir's `seen.json`.
    pub fn session(socket: PathBuf) -> Opts {
        let data = std::env::var_os("XDG_DATA_HOME")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
        Opts {
            socket,
            bus: None,
            config: None,
            contacts: data.map(|d| d.join("kpeoplevcard")),
            seen: paths::state_dir(&env).map(|d| d.join("seen.json")),
            memory: paths::state_dir(&env).map(|d| d.join("devices.json")),
        }
    }
}

/// What the service tells clients besides the state.
#[derive(Clone, Debug)]
pub enum Event {
    Sms {
        device: String,
        message: Message,
    },
    /// The phone sent a file or link (every role).
    Received {
        device: String,
        url: String,
    },
    /// The window is to show this device (`app` clients).
    Show {
        device: String,
        page: String,
    },
    /// The device's forwarded notifications changed (`app`, `cli`).
    Notified {
        device: String,
    },
    Bye,
}

pub struct Hub {
    pub kdc: Kdc,
    pub state: watch::Sender<ConnectState>,
    pub events: broadcast::Sender<Event>,
    pub sms: Mutex<SmsCache>,
    pub memory: Mutex<Memory>,
    pub hello: ServerMsg,
    pub stop: spectra_rt::sync::Notify,
    /// The device and page the window shows (`show`; empty: its own choice).
    pub window: Mutex<(String, String)>,
    /// Devices whose conversations were asked of the phone since their SMS
    /// plugin loaded.
    asked: Mutex<BTreeSet<String>>,
    contacts: Option<PathBuf>,
    config: Option<Config>,
}

impl Hub {
    /// The config now: a change applies to the next command.
    pub fn config(&self) -> Config {
        if let Some(c) = &self.config {
            return c.clone();
        }
        config::load(&config::source(&env)).unwrap_or_else(|e| {
            eprintln!("connect: {e:#}; the defaults instead");
            Config::default()
        })
    }

    /// The unread counts again, after the messages or `seen` changed.
    pub fn recount(&self) {
        let c = self.sms.lock().unwrap();
        self.state.send_if_modified(|s| c.count_into(s));
    }
}

pub async fn serve(o: Opts) -> anyhow::Result<()> {
    let Some(bound) = spectra_servicekit::socket::claim(&o.socket, Duration::from_secs(2)).await?
    else {
        eprintln!("connect: one is already running ({})", o.socket.display());
        return Ok(());
    };
    let kdc = match &o.bus {
        Some(a) => Kdc::at(a).await?,
        None => Kdc::session().await?,
    };
    let me = spectra_connect_core::launch::Build::running();
    let (state, _) = watch::channel(ConnectState::default());
    let (events, _) = broadcast::channel(256);
    let mut sms = SmsCache::default();
    sms.seen = seen::Seen::load(o.seen);
    let hub = Arc::new(Hub {
        kdc,
        state,
        events,
        sms: Mutex::new(sms),
        memory: Mutex::new(Memory::load(o.memory)),
        hello: ServerMsg::Hello {
            version: VERSION,
            pid: std::process::id(),
            build: me.id,
            exe: me.exe,
        },
        stop: spectra_rt::sync::Notify::new(),
        window: Mutex::new(Default::default()),
        asked: Mutex::new(BTreeSet::new()),
        contacts: o.contacts,
        config: o.config,
    });
    eprintln!(
        "connect: service {} on {}",
        std::process::id(),
        o.socket.display()
    );
    // Signals first, so no change between the first read and the watch is lost.
    let signals = hub.kdc.signals().await?;
    follow::refresh(&hub).await;
    let follower = spectra_rt::spawn(follow::run(hub.clone(), signals));
    let (listener, release) = bound.into_parts();
    let server = spectra_rt::spawn(client::accept(listener, hub.clone()));
    let shutdown = spectra_servicekit::signal::shutdown()?;
    spectra_rt::future::or(shutdown, hub.stop.notified()).await;
    hub.memory.lock().unwrap().save();
    let _ = hub.events.send(Event::Bye);
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    release.release();
    server.abort();
    follower.abort();
    eprintln!("connect: stopped");
    Ok(())
}
