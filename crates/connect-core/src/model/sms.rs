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

/// A contact from the phone (KDE Connect's contacts plugin keeps them as
/// vCards): its name and numbers. Private like a message.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub name: String,
    pub numbers: Vec<String>,
}

/// What a number is matched by: its last nine digits (or all, when fewer),
/// so `+49 170 1234567` and `0170 1234567` are one number.
pub fn number_key(number: &str) -> String {
    let digits: Vec<char> = number.chars().filter(char::is_ascii_digit).collect();
    digits[digits.len().saturating_sub(9)..].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_match_by_their_end() {
        assert_eq!(number_key("+49 170 1234567"), number_key("0170 1234567"));
        assert_ne!(
            number_key("+49 170 0000 0001"),
            number_key("+49 170 0000 0002")
        );
        assert_eq!(number_key("112"), "112");
        assert_eq!(number_key("Alice"), "");
    }
}
