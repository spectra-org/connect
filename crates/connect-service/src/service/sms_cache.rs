//! The messages the service saw, per device and conversation, newest first.
//! kdeconnectd keeps its own cache; this one answers `messages` at once with
//! what came so far, says when the phone last sent any (`synced`) and which
//! conversations count as unread: the newest message is incoming, unread on
//! the phone, and newer than what the window marked seen (`Seen`).

use std::collections::BTreeMap;

use spectra_connect_core::model::{ConnectState, Message};

use super::seen::Seen;

#[derive(Default)]
pub struct SmsCache {
    by_device: BTreeMap<String, BTreeMap<i64, Vec<Message>>>,
    synced: BTreeMap<String, i64>,
    pub seen: Seen,
}

impl SmsCache {
    /// Adds or replaces (same uid) a message; false when it was known as is.
    pub fn add(&mut self, device: &str, m: Message) -> bool {
        let thread = self
            .by_device
            .entry(device.to_owned())
            .or_default()
            .entry(m.thread)
            .or_default();
        if let Some(i) = thread.iter().position(|x| x.uid == m.uid) {
            if thread[i] == m {
                return false;
            }
            thread.remove(i);
        }
        let at = thread
            .iter()
            .position(|x| (x.date, x.uid) < (m.date, m.uid))
            .unwrap_or(thread.len());
        thread.insert(at, m);
        true
    }

    /// The phone sent messages now (`now`: ms since the epoch).
    pub fn synced_at(&mut self, device: &str, now: i64) {
        self.synced.insert(device.to_owned(), now);
    }

    /// When the phone last sent messages (ms; 0: not yet).
    pub fn synced(&self, device: &str) -> i64 {
        self.synced.get(device).copied().unwrap_or(0)
    }

    /// `count` messages of a conversation after the `skip` newest.
    pub fn messages(&self, device: &str, thread: i64, skip: usize, count: usize) -> Vec<Message> {
        self.by_device
            .get(device)
            .and_then(|d| d.get(&thread))
            .map(|t| t.iter().skip(skip).take(count).cloned().collect())
            .unwrap_or_default()
    }

    /// The conversations that count as unread, by thread id.
    pub fn unread(&self, device: &str) -> Vec<i64> {
        let Some(d) = self.by_device.get(device) else {
            return Vec::new();
        };
        d.iter()
            .filter(|(t, msgs)| {
                msgs.first().is_some_and(|m| {
                    m.kind.incoming() && !m.read && m.date > self.seen.date(device, **t)
                })
            })
            .map(|(t, _)| *t)
            .collect()
    }

    /// Marks a conversation seen up to its newest message; true when that
    /// changed anything.
    pub fn mark_seen(&mut self, device: &str, thread: i64) -> bool {
        let newest = self
            .by_device
            .get(device)
            .and_then(|d| d.get(&thread))
            .and_then(|t| t.first())
            .map_or(0, |m| m.date);
        self.seen.mark(device, thread, newest)
    }

    /// Sets each device's `unread` count; true when one changed.
    pub fn count_into(&self, s: &mut ConnectState) -> bool {
        let mut changed = false;
        for d in &mut s.devices {
            let n = self.unread(&d.id).len() as u32;
            changed |= d.unread != n;
            d.unread = n;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_connect_core::model::{Device, MessageKind};

    fn m(uid: i32, date: i64, body: &str) -> Message {
        Message {
            thread: 7,
            uid,
            date,
            body: body.into(),
            ..Default::default()
        }
    }

    #[test]
    fn newest_first_without_doubles() {
        let mut c = SmsCache::default();
        assert!(c.add("p", m(1, 100, "a")));
        assert!(c.add("p", m(3, 300, "c")));
        assert!(c.add("p", m(2, 200, "b")));
        assert!(!c.add("p", m(2, 200, "b")));
        assert!(c.add("p", m(2, 200, "b, read")));
        let bodies = |v: Vec<Message>| v.into_iter().map(|m| m.body).collect::<Vec<_>>();
        assert_eq!(bodies(c.messages("p", 7, 0, 10)), ["c", "b, read", "a"]);
        assert_eq!(bodies(c.messages("p", 7, 1, 1)), ["b, read"]);
        assert!(c.messages("p", 8, 0, 10).is_empty());
        assert!(c.messages("q", 7, 0, 10).is_empty());
    }

    #[test]
    fn unread_until_read_on_the_phone_or_seen_here() {
        let inbox = |thread: i64, uid: i32, date: i64, read: bool| Message {
            thread,
            uid,
            date,
            kind: MessageKind::Inbox,
            read,
            ..Default::default()
        };
        let mut c = SmsCache::default();
        c.add("p", inbox(1, 1, 100, false));
        c.add("p", inbox(2, 1, 100, true));
        c.add("p", inbox(3, 1, 100, false));
        c.add(
            "p",
            Message {
                thread: 3,
                uid: 2,
                date: 200,
                kind: MessageKind::Sent,
                ..Default::default()
            },
        );
        assert_eq!(c.unread("p"), [1], "read, and answered, are not unread");
        let mut s = ConnectState {
            order_set: false,
            decorations: String::new(),
            available: true,
            devices: vec![Device {
                id: "p".into(),
                ..Default::default()
            }],
        };
        assert!(c.count_into(&mut s));
        assert_eq!(s.devices[0].unread, 1);
        assert!(c.mark_seen("p", 1));
        assert!(!c.mark_seen("p", 1));
        assert!(c.unread("p").is_empty());
        c.add("p", inbox(1, 2, 300, false));
        assert_eq!(c.unread("p"), [1], "a newer message counts again");
        assert!(!c.count_into(&mut s));
    }
}
