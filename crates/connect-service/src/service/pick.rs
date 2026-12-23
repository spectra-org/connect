//! `send_pick`: the file chooser portal, then each picked file to the
//! device. Runs on a task of its own (`client`): the chooser stays open as
//! long as the user likes, and the client's other commands and states go on.

use std::sync::Arc;

use spectra_connect_core::protocol::ServerMsg;

use super::Hub;
use super::commands::{able, device};
use spectra_portal::{Ask, Picked};

pub async fn run(hub: Arc<Hub>, seq: u64, query: String, parent: String) -> ServerMsg {
    match pick(&hub, &query, &parent).await {
        Ok((device, count)) => ServerMsg::Sent { seq, device, count },
        Err(error) => ServerMsg::Done { seq, error },
    }
}

async fn pick(hub: &Hub, query: &str, parent: &str) -> Result<(String, u32), String> {
    let d = device(hub, query)?;
    able(&d, d.can.share, "share")?;
    let title = format!("Send to {}", d.name);
    let ask = Ask {
        title,
        parent: parent.into(),
        ..Ask::default()
    };
    let picked = spectra_portal::pick(hub.kdc.connection(), &ask).await;
    let uris = match picked.map_err(|e| e.to_string())? {
        Picked::Uris(u) => u,
        Picked::Cancelled => return Ok((d.id, 0)),
    };
    // It may have gone while the chooser was open.
    let d = device(hub, &d.id)?;
    able(&d, d.can.share, "share")?;
    // kdeconnectd sends a file only for a file:// URL; the portal gives those.
    let files: Vec<&String> = uris.iter().filter(|u| u.starts_with("file://")).collect();
    let mut sent = 0u32;
    for u in &files {
        if let Err(e) = hub.kdc.share_url(&d.id, u).await {
            return Err(if sent == 0 {
                format!("kdeconnectd: {e}")
            } else {
                format!("sent {sent} of {}; kdeconnectd: {e}", files.len())
            });
        }
        sent += 1;
    }
    Ok((d.id, sent))
}
