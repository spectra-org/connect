//! SMS and MMS as kdeconnectd's conversations interface gives them. Private:
//! the service sends them only to the app and the CLI, never to a host
//! (Spectra's daemon).

use serde::{Deserialize, Serialize};

/// One message of a conversation (a thread on the phone).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// The conversation (the phone's thread id).
    pub thread: i64,
    /// The phone's id of the message, unique within its thread.
    pub uid: i32,
    /// Milliseconds since the epoch.
    pub date: i64,
    pub body: String,
    /// The other side: one number, or several in a group.
    pub addresses: Vec<String>,
    pub kind: MessageKind,
    pub read: bool,
    /// The phone's SIM (subscription) id; -1 when it did not say.
    pub sub_id: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
}

/// The phone's message box (Android's `Telephony.TextBasedSmsColumns.TYPE`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    Inbox,
    Sent,
    Draft,
    Outbox,
    Failed,
    Queued,
    #[default]
    Other,
}

impl MessageKind {
    pub fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Inbox,
            2 => Self::Sent,
            3 => Self::Draft,
            4 => Self::Outbox,
            5 => Self::Failed,
            6 => Self::Queued,
            _ => Self::Other,
        }
    }

    pub fn incoming(self) -> bool {
        self == Self::Inbox
    }
}

/// An MMS part; its content stays on the phone until asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub part: i64,
    pub mime: String,
    /// The phone's file name of the part.
    pub id: String,
}
