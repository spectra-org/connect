//! A fake file chooser portal (`org.freedesktop.portal.Desktop`'s
//! FileChooser) on the test's private bus: `OpenFile` answers with the
//! files the test set, a cancel, or never (a chooser left open). Its
//! `Response` goes out before the call's reply, on the path the
//! `handle_token` names, as the real portal does.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use zbus::message::Header;
use zbus::{Connection, interface};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use crate::portal::{NAME, PATH, REQUEST, request_path};

/// What the chooser does.
#[derive(Clone, Debug)]
pub enum Answer {
    Files(Vec<String>),
    Cancel,
    /// Stays open.
    Never,
}

#[derive(Debug)]
pub struct Asked {
    pub parent: String,
    pub title: String,
    pub multiple: bool,
}

struct Chooser {
    answer: Arc<Mutex<Answer>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

#[interface(name = "org.freedesktop.portal.FileChooser")]
impl Chooser {
    #[zbus(name = "OpenFile")]
    async fn open_file(
        &self,
        #[zbus(header)] hdr: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        parent: String,
        title: String,
        options: HashMap<String, OwnedVariant>,
    ) -> OwnedObjectPath {
        let token = options
            .get("handle_token")
            .and_then(|v| String::try_from(v.try_clone().ok()?).ok())
            .unwrap_or_else(|| "t".into());
        let multiple = options
            .get("multiple")
            .and_then(|v| bool::try_from(v).ok())
            .unwrap_or(false);
        let sender = hdr.sender().map(|s| s.to_string()).unwrap_or_default();
        let path = request_path(&sender, &token);
        self.asked.lock().unwrap().push(Asked {
            parent,
            title,
            multiple,
        });
        let answer = self.answer.lock().unwrap().clone();
        let (code, uris) = match answer {
            Answer::Files(u) => (0u32, u),
            Answer::Cancel => (1, Vec::new()),
            Answer::Never => return OwnedObjectPath::try_from(path).unwrap(),
        };
        let mut results: HashMap<&str, Variant> = HashMap::new();
        if code == 0 {
            results.insert("uris", Variant::from(uris));
        }
        conn.emit_signal(
            Some(sender.as_str()),
            path.as_str(),
            REQUEST,
            "Response",
            &(code, results),
        )
        .await
        .expect("fake portal: Response");
        OwnedObjectPath::try_from(path).unwrap()
    }
}

pub struct FakePortal {
    _conn: Connection,
    answer: Arc<Mutex<Answer>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl FakePortal {
    pub async fn start(address: &str, answer: Answer) -> FakePortal {
        let answer = Arc::new(Mutex::new(answer));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let conn = zbus::connection::Builder::address(address)
            .serve_at(
                PATH,
                Chooser {
                    answer: answer.clone(),
                    asked: asked.clone(),
                },
            )
            .name(NAME)
            .build()
            .await
            .expect("fake portal: bus");
        FakePortal {
            _conn: conn,
            answer,
            asked,
        }
    }

    pub fn answer(&self, a: Answer) {
        *self.answer.lock().unwrap() = a;
    }

    /// What each `OpenFile` was asked: parent, title, multiple.
    pub fn asked(&self) -> Vec<(String, String, bool)> {
        self.asked
            .lock()
            .unwrap()
            .iter()
            .map(|a| (a.parent.clone(), a.title.clone(), a.multiple))
            .collect()
    }
}
