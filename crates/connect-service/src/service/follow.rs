//! Following kdeconnectd: a message goes to the clients as it comes; any
//! other signal reads the whole state again once the burst is over (a
//! device's arrival is a dozen signals), and clients get it when it changed.
//! A device whose SMS plugin just loaded is asked for its conversations, so
//! the unread counts are there without a window.

use std::time::Duration;

use spectra_connect_core::model::order;
use spectra_rt::stream::{Stream, StreamExt};

use super::{Event, Hub};
use crate::kdeconnect::watch::Signal;

/// How long a burst of signals may go on before the state is read.
const SETTLE: Duration = Duration::from_millis(50);

pub async fn refresh(hub: &Hub) {
    let mut s = hub.kdc.snapshot().await;
    let fresh: Vec<String> = {
        let mut asked = hub.asked.lock().unwrap();
        asked.retain(|id| s.devices.iter().any(|d| &d.id == id && d.can.sms));
        s.devices
            .iter()
            .filter(|d| d.can.sms && asked.insert(d.id.clone()))
            .map(|d| d.id.clone())
            .collect()
    };
    hub.memory.lock().unwrap().apply(&mut s, now_ms());
    let cfg = hub.config();
    let order = cfg.devices;
    s.decorations = cfg.window.decorations.as_str().into();
    s.order_set = order::configured(&order);
    if s.order_set {
        s.devices.iter_mut().for_each(|d| d.main = false);
    }
    order::sort(&mut s.devices, &order);
    hub.sms.lock().unwrap().count_into(&mut s);
    hub.state.send_if_modified(|now| {
        let changed = *now != s;
        *now = s;
        changed
    });
    for id in fresh {
        // The phone answers with conversationCreated signals.
        if let Err(e) = hub.kdc.refresh_conversations(&id).await {
            eprintln!("connect: asking for the conversations: {e}");
        }
    }
}

pub async fn run(hub: std::sync::Arc<Hub>, mut signals: impl Stream<Item = Signal> + Unpin) {
    while let Some(s) = signals.next().await {
        let mut dirty = take(&hub, s);
        // The rest of the burst.
        while let Ok(next) = spectra_rt::time::timeout(SETTLE, signals.next()).await {
            match next {
                Some(s) => dirty |= take(&hub, s),
                None => break,
            }
        }
        if dirty {
            refresh(&hub).await;
        }
    }
    eprintln!("connect: the bus went away");
    hub.stop.notify_one();
}

/// A message goes out at once; true: the state needs reading.
fn take(hub: &Hub, s: Signal) -> bool {
    match s {
        Signal::Sms { device, message } => {
            let new = {
                let mut c = hub.sms.lock().unwrap();
                c.synced_at(&device, now_ms());
                c.add(&device, message.clone())
            };
            if new {
                hub.recount();
                let _ = hub.events.send(Event::Sms { device, message });
            }
            false
        }
        Signal::Received { device, url } => {
            let _ = hub.events.send(Event::Received { device, url });
            false
        }
        Signal::Notified { device } => {
            let _ = hub.events.send(Event::Notified { device });
            false
        }
        Signal::Changed => true,
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}
