//! The messages the service saw, per device and conversation, newest first.
//! kdeconnectd keeps its own cache; this one answers `messages` at once with
//! what came so far.

use std::collections::BTreeMap;

use spectra_connect_core::model::Message;

#[derive(Default)]
pub struct SmsCache {
    by_device: BTreeMap<String, BTreeMap<i64, Vec<Message>>>,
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

    /// `count` messages of a conversation after the `skip` newest.
    pub fn messages(&self, device: &str, thread: i64, skip: usize, count: usize) -> Vec<Message> {
        self.by_device
            .get(device)
            .and_then(|d| d.get(&thread))
            .map(|t| t.iter().skip(skip).take(count).cloned().collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
