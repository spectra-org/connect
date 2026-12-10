//! The desktop's file chooser through the XDG portal
//! (`org.freedesktop.portal.FileChooser`): whichever backend the session's
//! portal config names (Spectra Files', GTK's, KDE's) shows it. The answer
//! comes as the Request object's `Response` signal, not as the call's reply.

use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, Ordering};

use spectra_rt::stream::StreamExt;
use zbus::message::Type as MsgType;
use zbus::{Connection, MatchRule, MessageStream};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

pub const NAME: &str = "org.freedesktop.portal.Desktop";
pub const PATH: &str = "/org/freedesktop/portal/desktop";
pub const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
pub const REQUEST: &str = "org.freedesktop.portal.Request";

/// What the chooser answered.
#[derive(Debug, PartialEq)]
pub enum Picked {
    /// The URIs (`file://…`) of the picked files.
    Files(Vec<String>),
    Cancelled,
}

/// The Request object a call with `token` gets (the portal's documented
/// path), so the `Response` is listened for before the call is made.
pub fn request_path(unique_name: &str, token: &str) -> String {
    let sender = unique_name.trim_start_matches(':').replace('.', "_");
    format!("{PATH}/request/{sender}/{token}")
}

fn token() -> String {
    static N: AtomicU64 = AtomicU64::new(0);
    format!(
        "spectra_connect_{}_{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

async fn responses(conn: &Connection, path: &str) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(MsgType::Signal)
        .interface(REQUEST)
        .member("Response")
        .path(path.to_owned())
        .build()?;
    MessageStream::for_match_rule(rule, conn, NonZeroUsize::new(4)).await
}

fn why(e: zbus::Error) -> String {
    // By the D-Bus error's name, whichever zbus error carries it.
    let s = e.to_string();
    let has = |n: &[&str]| {
        n.iter()
            .any(|n| s.contains(&format!("org.freedesktop.DBus.Error.{n}")))
    };
    if has(&["ServiceUnknown", "NameHasNoOwner"]) {
        "no file chooser: xdg-desktop-portal is not running".into()
    } else if has(&["UnknownMethod", "UnknownInterface", "UnknownObject"]) {
        "no file chooser: the portal has no FileChooser".into()
    } else {
        format!("file chooser: {s}")
    }
}

/// Asks for files (several allowed) under `title`; `parent` is the asking
/// window's handle or empty. Waits until the chooser closes.
pub async fn open_files(conn: &Connection, parent: &str, title: &str) -> Result<Picked, String> {
    let token = token();
    let me = conn
        .unique_name()
        .ok_or("file chooser: no unique name on the bus")?
        .to_string();
    let path = request_path(&me, &token);
    let mut stream = responses(conn, &path).await.map_err(why)?;
    let mut opts: HashMap<&str, Variant> = HashMap::new();
    opts.insert("handle_token", Variant::from(token.as_str()));
    opts.insert("multiple", Variant::from(true));
    opts.insert("modal", Variant::from(true));
    let reply = conn
        .call_method(
            Some(NAME),
            PATH,
            Some(CHOOSER),
            "OpenFile",
            &(parent, title, opts),
        )
        .await
        .map_err(why)?;
    let handle: OwnedObjectPath = reply.body().deserialize().map_err(why)?;
    // An old portal ignores the token: its own path, listened for now.
    if handle.as_str() != path {
        stream = responses(conn, handle.as_str()).await.map_err(why)?;
    }
    let m = stream
        .next()
        .await
        .ok_or("file chooser: the portal went away")?
        .map_err(why)?;
    let (code, results): (u32, HashMap<String, OwnedVariant>) =
        m.body().deserialize().map_err(why)?;
    match code {
        0 => {
            let uris = results
                .get("uris")
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| Vec::<String>::try_from(v).ok())
                .unwrap_or_default();
            Ok(Picked::Files(uris))
        }
        1 => Ok(Picked::Cancelled),
        _ => Err("the file chooser failed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_path_follows_the_sender() {
        assert_eq!(
            request_path(":1.42", "t_1"),
            "/org/freedesktop/portal/desktop/request/1_42/t_1"
        );
    }
}
