//! The service protocol: line JSON over the service's Unix socket
//! (`paths::socket`), every message an object with a `type`. See
//! docs/protocol.md.
//!
//! A client says `hello` with its role: the `app` (the SMS window) and the
//! `cli` get everything; a `host` (Spectra's daemon) gets the devices and
//! their state and may act on them, but never a message's text or number.

pub mod share;

use serde::{Deserialize, Serialize};

use crate::model::{ConnectState, Contact, Message, Notification, PluginState};

/// Bumped on any change a peer of another version could misread.
pub const VERSION: u32 = 1;

/// The window's pages (`show`'s `page`), in its tab order.
pub const PAGES: [&str; 6] = [
    "overview",
    "messages",
    "files",
    "commands",
    "notifications",
    "settings",
];

/// Who a client is (`hello`'s `role`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The connect app's own window.
    App,
    #[default]
    Cli,
    /// Spectra's daemon: no SMS.
    Host,
}

impl Role {
    /// Whether this client may see SMS (bodies, numbers).
    pub fn sees_sms(self) -> bool {
        self != Role::Host
    }
}

/// Client → service. Every command carries a `seq` that its `done` (or its
/// answer) brings back, and a `device`: an id, a name, or empty for the
/// default (`ConnectState::find`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Hello {
        #[serde(default)]
        client: String,
        #[serde(default)]
        role: Role,
    },
    /// A ping notification on the phone, with `message` or KDE Connect's "Ping!".
    Ping {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        #[serde(default)]
        message: String,
    },
    /// Find my phone: it rings until found.
    Ring {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// A file (a `file://` URL, `share::target` makes one from a path) or a
    /// link, sent to the phone.
    Share {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        url: String,
    },
    /// Files picked in the desktop's file chooser (the XDG portal's
    /// `FileChooser.OpenFile`, several at once), each sent as `share` sends
    /// a file; answered with `sent` (0: cancelled) or a `done` with the
    /// error. `parent`: the asking window's handle (`wayland:…`), or empty.
    SendPick {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        parent: String,
    },
    /// Text onto the phone's clipboard (KDE Connect's share of text).
    Text {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        text: String,
    },
    /// Runs one of the phone's commands (`Device::commands`) by key or name.
    Run {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        command: String,
    },
    /// Asks the device to pair.
    Pair {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// Accepts the device's pairing request.
    Accept {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// Rejects the device's pairing request (or cancels ours).
    Reject {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    Unpair {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// The conversations (each one's newest message); the phone is asked for
    /// fresh ones, which come as `sms` events. Not for a host.
    Conversations {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// The newest messages of a conversation known so far (`count`, 0: the
    /// config's `sms.messages`, beyond `skip` newer ones); the phone is asked
    /// for them, more come as `sms` events. Not for a host.
    Messages {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        thread: i64,
        #[serde(default)]
        skip: u32,
        #[serde(default)]
        count: u32,
    },
    /// An SMS to a conversation (`thread`) or to new numbers (`to`). Not for a host.
    SendSms {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thread: Option<i64>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        to: Vec<String>,
        text: String,
    },
    /// Marks a conversation seen in the window: it no longer counts as
    /// unread (`Device::unread`) until a newer message comes. Not for a host.
    Seen {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        thread: i64,
    },
    /// The phone's contacts (names for the numbers). Not for a host.
    Contacts {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// Mounts the phone's storage (KDE Connect's SFTP plugin) and answers
    /// `done` once it is mounted or failed; the state then has its
    /// `storage` (mount point, the phone's storage folders).
    Mount {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    Unmount {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// The window is to show this device (on `page`: `overview`, `messages`,
    /// `files`, `commands`, `notifications`, `settings`; empty: as it is):
    /// the service tells every `app` client now and each new one (`show`).
    Show {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        page: String,
    },
    /// The device's plugins (its supported ones), answered with `plugins`.
    Plugins {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// Turns one of the device's plugins on or off (kdeconnectd's per-device
    /// plugin config; it reloads the device's plugins).
    SetPlugin {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
        plugin: String,
        enabled: bool,
    },
    /// Looks for devices again (kdeconnectd's `forceOnNetworkChange`).
    Refresh {
        #[serde(default)]
        seq: u64,
    },
    /// Makes `device` the main device (first in the order, the default while
    /// in reach), kept in the service's state; empty: none. Refused while
    /// `[connect] devices` sets the order (`ConnectState::order_set`).
    SetMain {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// The notifications the device forwarded that kdeconnectd still holds,
    /// answered with `notifications`. Not for a host.
    Notifications {
        #[serde(default)]
        seq: u64,
        #[serde(default)]
        device: String,
    },
    /// Stops the service.
    Quit,
}

/// Service → client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Hello {
        version: u32,
        pid: u32,
        #[serde(default)]
        build: String,
        /// The real executable: another install (a store path, a dev
        /// checkout) differs (shell decision 108).
        #[serde(default, skip_serializing_if = "String::is_empty")]
        exe: String,
    },
    /// The whole state: after `hello` and on every change.
    State { state: ConnectState },
    /// A command's end: `error` empty when it went to kdeconnectd. KDE
    /// Connect does not say whether the phone got it.
    Done {
        seq: u64,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        error: String,
    },
    /// The answer to `send_pick`: how many files went to kdeconnectd
    /// (0: the picker was cancelled).
    Sent {
        seq: u64,
        device: String,
        count: u32,
    },
    /// The answer to `conversations`: each one's newest message, newest
    /// first; `unread`: the conversations that count as unread; `synced`:
    /// when the phone last sent messages (ms; 0: not since the service started).
    Conversations {
        seq: u64,
        device: String,
        conversations: Vec<Message>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        unread: Vec<i64>,
        #[serde(default)]
        synced: i64,
    },
    /// The answer to `messages`: newest first.
    Messages {
        seq: u64,
        device: String,
        thread: i64,
        messages: Vec<Message>,
    },
    /// A message kdeconnectd just learnt of (new, or fetched from the phone).
    Sms { device: String, message: Message },
    /// The answer to `contacts`.
    Contacts {
        seq: u64,
        device: String,
        contacts: Vec<Contact>,
    },
    /// Something the phone sent arrived (KDE Connect's share plugin):
    /// a file (`url` file://, `path` its local path) or a link (`url`).
    Received {
        device: String,
        url: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        path: String,
    },
    /// The window is to show this device (to `app` clients).
    Show {
        device: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        page: String,
    },
    /// The answer to `plugins`, in the window's order.
    Plugins {
        seq: u64,
        device: String,
        plugins: Vec<PluginState>,
    },
    /// The answer to `notifications`.
    Notifications {
        seq: u64,
        device: String,
        notifications: Vec<Notification>,
    },
    /// The device's forwarded notifications changed: ask `notifications`
    /// again (to `app` and `cli` clients).
    Notified { device: String },
    /// The service stops.
    Bye,
}

impl ClientMsg {
    /// The command's `seq` (0 for `hello` and `quit`).
    pub fn seq(&self) -> u64 {
        match self {
            ClientMsg::Hello { .. } | ClientMsg::Quit => 0,
            ClientMsg::Ping { seq, .. }
            | ClientMsg::Ring { seq, .. }
            | ClientMsg::Share { seq, .. }
            | ClientMsg::SendPick { seq, .. }
            | ClientMsg::Text { seq, .. }
            | ClientMsg::Run { seq, .. }
            | ClientMsg::Pair { seq, .. }
            | ClientMsg::Accept { seq, .. }
            | ClientMsg::Reject { seq, .. }
            | ClientMsg::Unpair { seq, .. }
            | ClientMsg::Conversations { seq, .. }
            | ClientMsg::Messages { seq, .. }
            | ClientMsg::SendSms { seq, .. }
            | ClientMsg::Seen { seq, .. }
            | ClientMsg::Contacts { seq, .. }
            | ClientMsg::Mount { seq, .. }
            | ClientMsg::Unmount { seq, .. }
            | ClientMsg::Show { seq, .. }
            | ClientMsg::Plugins { seq, .. }
            | ClientMsg::SetPlugin { seq, .. }
            | ClientMsg::SetMain { seq, .. }
            | ClientMsg::Refresh { seq }
            | ClientMsg::Notifications { seq, .. } => *seq,
        }
    }

    /// Whether it reads or sends SMS (refused to a host).
    pub fn is_sms(&self) -> bool {
        matches!(
            self,
            ClientMsg::Conversations { .. }
                | ClientMsg::Messages { .. }
                | ClientMsg::SendSms { .. }
                | ClientMsg::Seen { .. }
                | ClientMsg::Contacts { .. }
        )
    }

    /// Whether it reads what a device sent (SMS, forwarded notifications):
    /// refused to a host.
    pub fn is_private(&self) -> bool {
        self.is_sms() || matches!(self, ClientMsg::Notifications { .. })
    }
}

#[cfg(test)]
mod tests;
