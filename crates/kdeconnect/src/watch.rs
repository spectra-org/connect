//! kdeconnectd's signals. Its plugins' properties change without
//! PropertiesChanged; each change has a signal of its own (battery
//! `refreshed`, device `reachableChanged`, `pairStateChanged`,
//! `pluginsChanged`, daemon `deviceAdded`, …). Rather than follow each, any
//! of them means "read again"; only the conversations' signals carry what
//! they say (a message).

use std::num::NonZeroUsize;

use spectra_connect_core::model::Message;
use spectra_rt::stream::{Stream, StreamExt};
use zbus::message::Type as MsgType;
use zbus::{MatchRule, MessageStream};

use super::sms::InVariant;
use super::{Kdc, NAME, device_of, iface};

/// What one signal means.
#[derive(Debug, PartialEq)]
pub enum Signal {
    /// A message kdeconnectd learnt of.
    Sms { device: String, message: Message },
    /// The phone sent a file or a link (share plugin's shareReceived):
    /// a file's URL (file://…) once it is complete, or the link.
    Received { device: String, url: String },
    /// The device's forwarded notifications changed.
    Notified { device: String },
    /// Something else: read the state again.
    Changed,
}

impl Kdc {
    /// Every signal of kdeconnectd and its name's owner changes (it started,
    /// stopped or restarted).
    pub async fn signals(&self) -> zbus::Result<impl Stream<Item = Signal> + Unpin + use<>> {
        let queue = NonZeroUsize::new(256);
        let ours = MatchRule::builder()
            .msg_type(MsgType::Signal)
            .sender(NAME)
            .build()?;
        let owner = MatchRule::builder()
            .msg_type(MsgType::Signal)
            .sender("org.freedesktop.DBus")
            .interface("org.freedesktop.DBus")
            .member("NameOwnerChanged")
            .add_arg(NAME)
            .build()?;
        let a = MessageStream::for_match_rule(ours, &self.conn, queue).await?;
        let b = MessageStream::for_match_rule(owner, &self.conn, queue).await?;
        let both = spectra_rt::stream::or(a, b);
        Ok(both.filter_map(|m| m.ok().and_then(|m| classify(&m))))
    }
}

/// `None`: not kdeconnectd's (another name's owner changed).
pub fn classify(m: &zbus::Message) -> Option<Signal> {
    let h = m.header();
    let member = h.member()?.as_str().to_owned();
    let iface_name = h.interface().map(|i| i.as_str().to_owned());
    if member == "NameOwnerChanged" {
        let (name, _, _): (String, String, String) = m.body().deserialize().ok()?;
        return (name == NAME).then_some(Signal::Changed);
    }
    if iface_name.as_deref() == Some(iface::CONVERSATIONS)
        && matches!(
            member.as_str(),
            "conversationCreated" | "conversationUpdated"
        )
    {
        let device = device_of(h.path()?.as_str())?.to_owned();
        let (v,): (InVariant,) = m.body().deserialize().ok()?;
        return Some(Signal::Sms {
            device,
            message: v.0.into(),
        });
    }
    if iface_name.as_deref() == Some(iface::SHARE) && member == "shareReceived" {
        let device = device_of(h.path()?.as_str())?.to_owned();
        let (url,): (String,) = m.body().deserialize().ok()?;
        return Some(Signal::Received { device, url });
    }
    if iface_name.as_deref() == Some(iface::NOTIFICATIONS) {
        let device = device_of(h.path()?.as_str())?.to_owned();
        return Some(Signal::Notified { device });
    }
    if iface_name.as_deref() == Some(iface::CONVERSATIONS) {
        // conversationLoaded, conversationRemoved, attachmentReceived: the
        // state has no SMS in it.
        return None;
    }
    Some(Signal::Changed)
}
