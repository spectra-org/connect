//! A client's command: the device it names (`ConnectState::find`), whether
//! that device can do it now, then kdeconnectd. A host never gets SMS.

use spectra_connect_core::model::{Device, Message, Pairing};
use spectra_connect_core::protocol::{ClientMsg, PAGES, Role, ServerMsg};

use super::{Event, Hub, contacts, follow};
use spectra_connect_core::model::order;

pub async fn run(hub: &Hub, role: Role, m: ClientMsg) -> Vec<ServerMsg> {
    let seq = m.seq();
    match answer(hub, role, m).await {
        Ok(Some(reply)) => vec![reply],
        Ok(None) => vec![done(seq, "")],
        Err(e) => vec![done(seq, &e)],
    }
}

fn done(seq: u64, error: &str) -> ServerMsg {
    ServerMsg::Done {
        seq,
        error: error.to_owned(),
    }
}

/// The device a command names, as the state has it now.
pub(super) fn device(hub: &Hub, query: &str) -> Result<Device, String> {
    let cfg = hub.config();
    let state = hub.state.borrow();
    if !state.available {
        return Err("kdeconnectd is not running (KDE Connect: services.kdeconnect)".into());
    }
    state.find(query, &cfg.devices).cloned()
}

/// Why `d` cannot use `what` (its plugin `plugin`) now.
pub(super) fn able(d: &Device, ok: bool, what: &str) -> Result<(), String> {
    if ok {
        return Ok(());
    }
    Err(if !d.paired {
        format!("{} is not paired", d.name)
    } else if !d.reachable {
        format!("{} is not in reach", d.name)
    } else {
        format!("{} has KDE Connect's {what} plugin off", d.name)
    })
}

fn bus(r: zbus::Result<()>) -> Result<Option<ServerMsg>, String> {
    r.map(|_| None).map_err(|e| format!("kdeconnectd: {e}"))
}

async fn answer(hub: &Hub, role: Role, m: ClientMsg) -> Result<Option<ServerMsg>, String> {
    if m.is_private() && !role.sees_sms() {
        let what = if m.is_sms() {
            "SMS are"
        } else {
            "notifications are"
        };
        return Err(format!("{what} not for a host"));
    }
    let k = &hub.kdc;
    match m {
        ClientMsg::Hello { .. } | ClientMsg::Quit => Ok(None),
        ClientMsg::Ping {
            device: q, message, ..
        } => {
            let d = device(hub, &q)?;
            able(&d, d.can.ping, "ping")?;
            bus(k.ping(&d.id, &message).await)
        }
        ClientMsg::Ring { device: q, .. } => {
            let d = device(hub, &q)?;
            able(&d, d.can.ring, "find my phone")?;
            bus(k.ring(&d.id).await)
        }
        ClientMsg::Share { device: q, url, .. } => {
            let d = device(hub, &q)?;
            able(&d, d.can.share, "share")?;
            bus(k.share_url(&d.id, &url).await)
        }
        // `client` runs it on a task of its own (`pick`).
        ClientMsg::SendPick { .. } => Err("send_pick runs on its own task".into()),
        ClientMsg::Text {
            device: q, text, ..
        } => {
            let d = device(hub, &q)?;
            able(&d, d.can.share, "share")?;
            bus(k.share_text(&d.id, &text).await)
        }
        ClientMsg::Run {
            device: q, command, ..
        } => {
            let d = device(hub, &q)?;
            able(&d, d.can.commands, "run commands")?;
            let c = d
                .commands
                .iter()
                .find(|c| c.key == command || c.name.eq_ignore_ascii_case(&command))
                .ok_or_else(|| {
                    let names: Vec<&str> = d.commands.iter().map(|c| c.name.as_str()).collect();
                    format!(
                        "{} has no command {command:?} ({})",
                        d.name,
                        names.join(", ")
                    )
                })?;
            bus(k.run_command(&d.id, &c.key).await)
        }
        ClientMsg::Pair { device: q, .. } => {
            let d = device(hub, &q)?;
            if d.paired {
                return Err(format!("{} is paired already", d.name));
            }
            bus(k.request_pairing(&d.id).await)
        }
        ClientMsg::Accept { device: q, .. } => {
            let d = device(hub, &q)?;
            if d.pairing != Pairing::Incoming {
                return Err(format!("{} does not ask to pair", d.name));
            }
            bus(k.accept_pairing(&d.id).await)
        }
        ClientMsg::Reject { device: q, .. } => {
            let d = device(hub, &q)?;
            if d.pairing == Pairing::None {
                return Err(format!("no pairing with {} going on", d.name));
            }
            bus(k.cancel_pairing(&d.id).await)
        }
        ClientMsg::Unpair { device: q, .. } => {
            let d = device(hub, &q)?;
            if !d.paired {
                return Err(format!("{} is not paired", d.name));
            }
            bus(k.unpair(&d.id).await)
        }
        ClientMsg::Conversations { seq, device: q } => {
            let d = device(hub, &q)?;
            able(&d, d.can.sms, "SMS")?;
            let mut list = k
                .conversations(&d.id)
                .await
                .map_err(|e| format!("kdeconnectd: {e}"))?;
            {
                let mut c = hub.sms.lock().unwrap();
                for m in &list {
                    c.add(&d.id, m.clone());
                }
            }
            hub.recount();
            // Fresh ones from the phone come as `sms`.
            let _ = k.refresh_conversations(&d.id).await;
            newest_first(&mut list);
            let (unread, synced) = {
                let c = hub.sms.lock().unwrap();
                (c.unread(&d.id), c.synced(&d.id))
            };
            Ok(Some(ServerMsg::Conversations {
                seq,
                device: d.id,
                conversations: list,
                unread,
                synced,
            }))
        }
        ClientMsg::Messages {
            seq,
            device: q,
            thread,
            skip,
            count,
        } => {
            let d = device(hub, &q)?;
            able(&d, d.can.sms, "SMS")?;
            let count = if count == 0 {
                hub.config().sms.messages
            } else {
                count
            };
            let (start, end) = (skip as i32, skip.saturating_add(count) as i32);
            k.request_messages(&d.id, thread, start, end)
                .await
                .map_err(|e| format!("kdeconnectd: {e}"))?;
            let messages =
                hub.sms
                    .lock()
                    .unwrap()
                    .messages(&d.id, thread, skip as usize, count as usize);
            Ok(Some(ServerMsg::Messages {
                seq,
                device: d.id,
                thread,
                messages,
            }))
        }
        ClientMsg::Seen {
            device: q, thread, ..
        } => {
            let d = device(hub, &q)?;
            if hub.sms.lock().unwrap().mark_seen(&d.id, thread) {
                hub.recount();
            }
            Ok(None)
        }
        ClientMsg::Contacts { seq, device: q } => {
            let d = device(hub, &q)?;
            let contacts = hub
                .contacts
                .as_deref()
                .map(|root| contacts::read(root, &d.id))
                .unwrap_or_default();
            Ok(Some(ServerMsg::Contacts {
                seq,
                device: d.id,
                contacts,
            }))
        }
        ClientMsg::Mount { device: q, .. } => {
            let d = device(hub, &q)?;
            able(&d, d.can.browse, "SFTP (browse)")?;
            let ok = k
                .mount(&d.id)
                .await
                .map_err(|e| format!("kdeconnectd: {e}"))?;
            // The state shows it before `done` does.
            follow::refresh(hub).await;
            if ok {
                return Ok(None);
            }
            let why = k.mount_error(&d.id).await;
            Err(if why.is_empty() {
                format!("{}'s storage did not mount", d.name)
            } else {
                why
            })
        }
        ClientMsg::Unmount { device: q, .. } => {
            let d = device(hub, &q)?;
            able(&d, d.can.browse, "SFTP (browse)")?;
            bus(k.unmount(&d.id).await)?;
            follow::refresh(hub).await;
            Ok(None)
        }
        ClientMsg::Show {
            device: q, page, ..
        } => {
            let d = device(hub, &q)?;
            let page = page.trim().to_lowercase();
            if !page.is_empty() && !PAGES.contains(&page.as_str()) {
                return Err(format!("no page {page:?} ({})", PAGES.join(", ")));
            }
            *hub.window.lock().unwrap() = (d.id.clone(), page.clone());
            let _ = hub.events.send(Event::Show { device: d.id, page });
            Ok(None)
        }
        ClientMsg::Plugins { seq, device: q } => {
            let d = device(hub, &q)?;
            if !d.paired {
                return Err(format!("{} is not paired", d.name));
            }
            let plugins = k
                .plugin_states(&d.id, &d.supported)
                .await
                .map_err(|e| format!("kdeconnectd: {e}"))?;
            Ok(Some(ServerMsg::Plugins {
                seq,
                device: d.id,
                plugins,
            }))
        }
        ClientMsg::SetPlugin {
            device: q,
            plugin,
            enabled,
            ..
        } => {
            let d = device(hub, &q)?;
            if !d.paired {
                return Err(format!("{} is not paired", d.name));
            }
            if !d.supported.contains(&plugin) {
                return Err(format!("{} has no plugin {plugin:?}", d.name));
            }
            bus(k.set_plugin(&d.id, &plugin, enabled).await)
        }
        ClientMsg::SetMain { device: q, .. } => {
            if order::configured(&hub.config().devices) {
                return Err("the order is set in config ([connect] devices)".into());
            }
            let id = if q.trim().is_empty() {
                None
            } else {
                let d = device(hub, &q)?;
                if !d.paired {
                    return Err(format!("{} is not paired", d.name));
                }
                Some(d.id)
            };
            hub.memory.lock().unwrap().set_main(id);
            follow::refresh(hub).await;
            Ok(None)
        }
        ClientMsg::Refresh { .. } => {
            if !hub.state.borrow().available {
                return Err("kdeconnectd is not running (KDE Connect: services.kdeconnect)".into());
            }
            bus(k.force_on_network_change().await)
        }
        ClientMsg::Notifications { seq, device: q } => {
            let d = device(hub, &q)?;
            able(&d, d.can.notifications, "notifications")?;
            let notifications = k
                .notifications(&d.id)
                .await
                .map_err(|e| format!("kdeconnectd: {e}"))?;
            Ok(Some(ServerMsg::Notifications {
                seq,
                device: d.id,
                notifications,
            }))
        }
        ClientMsg::SendSms {
            device: q,
            thread,
            to,
            text,
            ..
        } => {
            let d = device(hub, &q)?;
            able(&d, d.can.sms, "SMS")?;
            if text.trim().is_empty() {
                return Err("an empty message".into());
            }
            match thread {
                Some(t) => bus(k.reply(&d.id, t, &text).await),
                None if !to.is_empty() => bus(k.send_new(&d.id, &to, &text).await),
                None => Err("to whom: a conversation or numbers".into()),
            }
        }
    }
}

fn newest_first(list: &mut [Message]) {
    list.sort_by_key(|a| std::cmp::Reverse((a.date, a.uid)));
}
