//! One connection: `hello`, then the state on every change, the events its
//! role may see, and the answers to its commands.

use std::sync::Arc;
use std::time::Duration;

use spectra_connect_core::protocol::{ClientMsg, Role, ServerMsg, share};
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};
use spectra_rt::net::{UnixListener, UnixStream};
use spectra_rt::sync::broadcast::error::RecvError;
use spectra_rt::sync::mpsc;
use spectra_servicekit::wire::line;

use super::{Event, Hub, commands, pick};

/// Accepts clients until the task is aborted.
pub async fn accept(listener: UnixListener, hub: Arc<Hub>) {
    let mut conns = spectra_rt::JoinSet::new();
    loop {
        spectra_rt::select! {
            a = listener.accept() => match a {
                Ok((s, _)) => conns.spawn(client(s, hub.clone())),
                Err(_) => spectra_rt::time::sleep(Duration::from_millis(100)).await,
            },
            Some(_) = conns.join_next() => {}
        }
    }
}

async fn client(s: UnixStream, hub: Arc<Hub>) {
    let mut w = s.clone();
    let mut lines = BufReader::new(s).lines();
    let mut state = hub.state.subscribe();
    let mut events = hub.events.subscribe();
    let mut role = Role::default();
    // Answers of commands that run on a task of their own (`send_pick`).
    let (later_tx, mut later) = mpsc::unbounded_channel::<ServerMsg>();
    if send(&mut w, &hub.hello).await.is_err() {
        return;
    }
    let first = ServerMsg::State {
        state: state.borrow_and_update().clone(),
    };
    if send(&mut w, &first).await.is_err() {
        return;
    }
    loop {
        let out: Vec<ServerMsg> = spectra_rt::select! {
            l = lines.next_line() => match l {
                Ok(Some(l)) => match serde_json::from_str::<ClientMsg>(&l) {
                    Ok(ClientMsg::Hello { role: r, .. }) => {
                        role = r;
                        // The window learns which device it is to show.
                        let (device, page) = hub.window.lock().unwrap().clone();
                        if r == Role::App && !device.is_empty() {
                            vec![ServerMsg::Show { device, page }]
                        } else {
                            Vec::new()
                        }
                    }
                    Ok(ClientMsg::Quit) => {
                        hub.stop.notify_one();
                        Vec::new()
                    }
                    Ok(ClientMsg::SendPick { seq, device, parent }) => {
                        let (hub, tx) = (hub.clone(), later_tx.clone());
                        // Dropped: it runs on, its answer comes through `later`.
                        drop(spectra_rt::spawn(async move {
                            let _ = tx.send(pick::run(hub, seq, device, parent).await);
                        }));
                        Vec::new()
                    }
                    Ok(m) => commands::run(&hub, role, m).await,
                    Err(e) => {
                        eprintln!("connect: a client's line: {e}");
                        Vec::new()
                    }
                },
                _ => return,
            },
            Some(m) = later.recv() => vec![m],
            c = state.changed() => match c {
                Ok(()) => vec![ServerMsg::State { state: state.borrow_and_update().clone() }],
                Err(_) => return,
            },
            e = events.recv() => match e {
                Ok(Event::Sms { device, message }) if role.sees_sms() => {
                    vec![ServerMsg::Sms { device, message }]
                }
                Ok(Event::Received { device, url }) => {
                    let path = share::local_path(&url);
                    vec![ServerMsg::Received { device, url, path }]
                }
                Ok(Event::Show { device, page }) if role == Role::App => {
                    vec![ServerMsg::Show { device, page }]
                }
                Ok(Event::Notified { device }) if role.sees_sms() => {
                    vec![ServerMsg::Notified { device }]
                }
                Ok(Event::Bye) => {
                    let _ = send(&mut w, &ServerMsg::Bye).await;
                    return;
                }
                Ok(_) | Err(RecvError::Lagged(_)) => Vec::new(),
                Err(RecvError::Closed) => return,
            },
        };
        for m in out {
            if send(&mut w, &m).await.is_err() {
                return;
            }
        }
    }
}

async fn send(w: &mut UnixStream, m: &ServerMsg) -> std::io::Result<()> {
    w.write_all(line(m).as_bytes()).await
}
