//! Which conversations the window has shown, up to which message's date,
//! per device: kdeconnectd cannot mark a message read on the phone, so the
//! window's "seen" is kept here (in the state dir, `seen.json`, thread ids
//! and dates only) for the unread counts.

use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Default)]
pub struct Seen {
    /// Where it is kept; `None`: only in memory.
    pub path: Option<PathBuf>,
    by_device: BTreeMap<String, BTreeMap<i64, i64>>,
}

impl Seen {
    /// Read from `path` (empty when it is missing or unreadable).
    pub fn load(path: Option<PathBuf>) -> Seen {
        let by_device = path
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice::<File>(&b).ok())
            .map(|f| f.devices)
            .unwrap_or_default();
        Seen { path, by_device }
    }

    /// The newest date seen of a conversation (0: never).
    pub fn date(&self, device: &str, thread: i64) -> i64 {
        self.by_device
            .get(device)
            .and_then(|d| d.get(&thread))
            .copied()
            .unwrap_or(0)
    }

    /// Seen up to `date`; true when that is newer than before (then saved).
    pub fn mark(&mut self, device: &str, thread: i64, date: i64) -> bool {
        let e = self
            .by_device
            .entry(device.to_owned())
            .or_default()
            .entry(thread)
            .or_default();
        if *e >= date {
            return false;
        }
        *e = date;
        self.save();
        true
    }

    fn save(&self) {
        let Some(p) = &self.path else {
            return;
        };
        let f = File {
            version: 1,
            devices: self.by_device.clone(),
        };
        let r = p
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(p, serde_json::to_vec(&f).unwrap_or_default()));
        if let Err(e) = r {
            eprintln!("connect: writing {}: {e}", p.display());
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct File {
    version: u32,
    devices: BTreeMap<String, BTreeMap<i64, i64>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_across_restarts() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("connect/seen.json");
        let mut s = Seen::load(Some(p.clone()));
        assert!(s.mark("p", 7, 100));
        assert!(!s.mark("p", 7, 50));
        let s = Seen::load(Some(p));
        assert_eq!(
            (s.date("p", 7), s.date("p", 8), s.date("q", 7)),
            (100, 0, 0)
        );
    }
}
