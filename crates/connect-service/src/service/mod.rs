//! `spectra-connect serve`: one service per session on the socket. It follows
//! kdeconnectd (`follow`), keeps the state and the SMS it saw, and answers
//! its clients (`client`, `commands`).

mod client;
mod commands;
mod follow;
mod sms_cache;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use spectra_connect_core::Config;
use spectra_connect_core::config;
use spectra_connect_core::model::{ConnectState, Message};
use spectra_connect_core::paths::env;
use spectra_connect_core::protocol::{ServerMsg, VERSION};
use spectra_rt::sync::{broadcast, watch};

use crate::kdeconnect::Kdc;
use sms_cache::SmsCache;

pub struct Opts {
    pub socket: PathBuf,
    /// The bus kdeconnectd is on; `None`: the session bus.
    pub bus: Option<String>,
    /// A fixed config (tests); `None`: read as the user set it, on each use.
    pub config: Option<Config>,
}

/// What the service tells every client besides the state.
#[derive(Clone, Debug)]
pub enum Event {
    Sms { device: String, message: Message },
    Bye,
}

pub struct Hub {
    pub kdc: Kdc,
    pub state: watch::Sender<ConnectState>,
    pub events: broadcast::Sender<Event>,
    pub sms: Mutex<SmsCache>,
    pub hello: ServerMsg,
    pub stop: spectra_rt::sync::Notify,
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
    let hub = Arc::new(Hub {
        kdc,
        state,
        events,
        sms: Mutex::new(SmsCache::default()),
        hello: ServerMsg::Hello {
            version: VERSION,
            pid: std::process::id(),
            build: me.id,
        },
        stop: spectra_rt::sync::Notify::new(),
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
    let _ = hub.events.send(Event::Bye);
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    release.release();
    server.abort();
    follower.abort();
    eprintln!("connect: stopped");
    Ok(())
}
