//! Following kdeconnectd: a message goes to the clients as it comes; any
//! other signal reads the whole state again once the burst is over (a
//! device's arrival is a dozen signals), and clients get it when it changed.

use std::time::Duration;

use spectra_rt::stream::{Stream, StreamExt};

use super::{Event, Hub};
use crate::kdeconnect::watch::Signal;

/// How long a burst of signals may go on before the state is read.
const SETTLE: Duration = Duration::from_millis(50);

pub async fn refresh(hub: &Hub) {
    let s = hub.kdc.snapshot().await;
    hub.state.send_if_modified(|now| {
        let changed = *now != s;
        *now = s;
        changed
    });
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
            if hub.sms.lock().unwrap().add(&device, message.clone()) {
                let _ = hub.events.send(Event::Sms { device, message });
            }
            false
        }
        Signal::Changed => true,
    }
}
