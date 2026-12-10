//! The conversations adaptor (plugins/sms/conversationsdbusinterface.h) and
//! its message type (models/conversationmessage.h). Every message travels in
//! a variant: `v` in the signals, `av` from activeConversations.

use serde::{Deserialize, Serialize};
use spectra_connect_core::model::{Attachment, Message, MessageKind};
use zbus::{OwnedVariant, Type};

use super::{Kdc, device_path, iface};

/// A ConversationMessage as Qt marshals it, `(isa(s)xiixixa(xsss))`:
/// event, body, addresses, date, type, read, threadID, uID, subID,
/// attachments (partID, mimeType, base64EncodedFile, uniqueIdentifier).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct RawMessage(
    pub i32,
    pub String,
    pub Vec<(String,)>,
    pub i64,
    pub i32,
    pub i32,
    pub i64,
    pub i32,
    pub i64,
    pub Vec<(i64, String, String, String)>,
);

/// A RawMessage in a variant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
#[zbus(signature = "v")]
pub struct InVariant(#[serde(with = "zbus::as_variant")] pub RawMessage);

/// A ConversationAddress in a variant (sendWithoutConversation's list).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
#[zbus(signature = "v")]
pub(crate) struct Address(#[serde(with = "zbus::as_variant")] pub (String,));

impl From<RawMessage> for Message {
    fn from(r: RawMessage) -> Message {
        Message {
            thread: r.6,
            uid: r.7,
            date: r.3,
            body: r.1,
            addresses: r.2.into_iter().map(|a| a.0).collect(),
            kind: MessageKind::from_code(r.4),
            read: r.5 != 0,
            sub_id: r.8,
            // The base64 thumbnail stays behind: the window asks for the file.
            attachments: r
                .9
                .into_iter()
                .map(|a| Attachment {
                    part: a.0,
                    mime: a.1,
                    id: a.3,
                })
                .collect(),
        }
    }
}

impl Kdc {
    /// kdeconnectd's cache: each conversation's newest message. Empty until
    /// the phone answered `refresh_conversations` once.
    pub async fn conversations(&self, id: &str) -> zbus::Result<Vec<Message>> {
        let v: Vec<InVariant> = self
            .call(
                &device_path(id),
                iface::CONVERSATIONS,
                "activeConversations",
                &(),
            )
            .await?;
        Ok(v.into_iter().map(|m| m.0.into()).collect())
    }

    /// Asks the phone for every conversation; they come as conversationCreated.
    pub async fn refresh_conversations(&self, id: &str) -> zbus::Result<()> {
        self.send(
            &device_path(id),
            iface::CONVERSATIONS,
            "requestAllConversationThreads",
            &(),
        )
        .await
    }

    /// Messages `start..end` of a conversation, newest first; they come as
    /// conversationUpdated (from the cache at once, the rest once the phone answered).
    pub async fn request_messages(
        &self,
        id: &str,
        thread: i64,
        start: i32,
        end: i32,
    ) -> zbus::Result<()> {
        self.send(
            &device_path(id),
            iface::CONVERSATIONS,
            "requestConversation",
            &(thread, start, end),
        )
        .await
    }

    /// An SMS to the conversation's numbers.
    pub async fn reply(&self, id: &str, thread: i64, text: &str) -> zbus::Result<()> {
        let none: Vec<OwnedVariant> = Vec::new();
        self.send(
            &device_path(id),
            iface::CONVERSATIONS,
            "replyToConversation",
            &(thread, text, none),
        )
        .await
    }

    /// An SMS to numbers without a conversation yet.
    pub async fn send_new(&self, id: &str, to: &[String], text: &str) -> zbus::Result<()> {
        let to: Vec<Address> = to.iter().map(|a| Address((a.clone(),))).collect();
        let none: Vec<OwnedVariant> = Vec::new();
        self.send(
            &device_path(id),
            iface::CONVERSATIONS,
            "sendWithoutConversation",
            &(to, text, none),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signature_is_qts() {
        assert_eq!(RawMessage::SIGNATURE.to_string(), "(isa(s)xiixixa(xsss))");
        assert_eq!(InVariant::SIGNATURE.to_string(), "v");
    }

    #[test]
    fn a_raw_message_becomes_ours() {
        let r = RawMessage(
            1,
            "hi".into(),
            vec![("+491".into(),)],
            1_700_000_000_000,
            2,
            1,
            7,
            42,
            -1,
            vec![(3, "image/png".into(), "QUJD".into(), "p.png".into())],
        );
        let m = Message::from(r);
        assert_eq!((m.thread, m.uid, m.body.as_str()), (7, 42, "hi"));
        assert_eq!(m.kind, MessageKind::Sent);
        assert!(m.read);
        assert_eq!(m.addresses, ["+491"]);
        assert_eq!(m.attachments[0].id, "p.png");
    }
}
