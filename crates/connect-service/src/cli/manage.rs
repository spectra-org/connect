//! `pair` (with the key and the wait), `plugins` and `notifications`.

use anyhow::{Context, bail};
use spectra_connect_core::model::{ConnectState, Pairing};
use spectra_connect_core::protocol::ClientMsg;
use spectra_connect_core::protocol::ServerMsg;
use spectra_servicekit::link::Link;

use super::{PAIR_WAIT, WAIT, command};

/// Asks the device to pair, prints the key both sides show and waits for
/// the other side (at most `PAIR_WAIT`).
pub(super) async fn pair(
    link: &mut Link,
    state: &ConnectState,
    query: &str,
    order: &[String],
) -> anyhow::Result<()> {
    let id = state
        .find(query, order)
        .map_err(anyhow::Error::msg)?
        .id
        .clone();
    command(
        link,
        ClientMsg::Pair {
            seq: 1,
            device: id.clone(),
        },
    )
    .await?;
    let mut key_shown = false;
    let end = std::time::Instant::now() + PAIR_WAIT;
    loop {
        let left = end.saturating_duration_since(std::time::Instant::now());
        let s = link
            .within(left, |m: ServerMsg| match m {
                ServerMsg::State { state } => Some(state),
                _ => None,
            })
            .await;
        let Some(s) = s else {
            bail!("no answer within {} s", PAIR_WAIT.as_secs());
        };
        let Some(d) = s.devices.iter().find(|d| d.id == id) else {
            bail!("the device went away");
        };
        if d.paired {
            println!("paired with {}", d.name);
            return Ok(());
        }
        if !key_shown && !d.key.is_empty() {
            println!(
                "check that {} shows the key {} and accept there",
                d.name, d.key
            );
            key_shown = true;
        }
        if d.pairing == Pairing::None {
            bail!("{} did not accept", d.name);
        }
    }
}

pub(super) async fn plugins(link: &mut Link, device: &str) -> anyhow::Result<()> {
    link.send(&ClientMsg::Plugins {
        seq: 1,
        device: device.into(),
    })
    .await?;
    let list = link
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Plugins {
                seq: 1, plugins, ..
            } => Some(Ok(plugins)),
            ServerMsg::Done { seq: 1, error } => Some(Err(error)),
            _ => None,
        })
        .await
        .context("no answer from the service")?
        .map_err(anyhow::Error::msg)?;
    for p in list {
        let on = if p.enabled { "on" } else { "off" };
        let id = p.id.strip_prefix("kdeconnect_").unwrap_or(&p.id);
        println!("{on}\t{id}\t{}", p.name);
    }
    Ok(())
}

pub(super) async fn notifications(link: &mut Link, device: &str) -> anyhow::Result<()> {
    link.send(&ClientMsg::Notifications {
        seq: 1,
        device: device.into(),
    })
    .await?;
    let list = link
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Notifications {
                seq: 1,
                notifications,
                ..
            } => Some(Ok(notifications)),
            ServerMsg::Done { seq: 1, error } => Some(Err(error)),
            _ => None,
        })
        .await
        .context("no answer from the service")?
        .map_err(anyhow::Error::msg)?;
    for n in list {
        println!("{}\t{}\t{}", n.app, n.title, n.text);
    }
    Ok(())
}
