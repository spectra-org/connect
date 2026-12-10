//! `send <device> [file|url]...`: the files and links named, or with none
//! the desktop's file chooser (`send_pick`).

use std::path::Path;

use anyhow::Context;
use spectra_connect_core::protocol::{ClientMsg, ServerMsg, share};
use spectra_servicekit::link::Link;

use super::{command, dev};

/// The commands `send`'s words make: one `share` per file or link, or one
/// `send_pick` when none is named.
pub(super) fn messages(args: &[String], cwd: &Path) -> Result<Vec<ClientMsg>, String> {
    let device = dev(args.first());
    let what = args.get(1..).unwrap_or_default();
    if what.is_empty() {
        return Ok(vec![ClientMsg::SendPick {
            seq: 1,
            device,
            parent: String::new(),
        }]);
    }
    what.iter()
        .map(|a| {
            Ok(ClientMsg::Share {
                seq: 1,
                device: device.clone(),
                url: share::target(a, cwd)?,
            })
        })
        .collect()
}

pub(super) async fn send(link: &mut Link, args: &[String]) -> anyhow::Result<()> {
    let cwd = std::env::current_dir()?;
    for m in messages(args, &cwd).map_err(anyhow::Error::msg)? {
        if !matches!(m, ClientMsg::SendPick { .. }) {
            command(link, m).await?;
            continue;
        }
        link.send(&m).await?;
        // The chooser stays open as long as the user likes: no time limit.
        let r = link
            .until(|r: ServerMsg| match r {
                ServerMsg::Sent { seq: 1, count, .. } => Some(Ok(count)),
                ServerMsg::Done { seq: 1, error } => Some(Err(error)),
                _ => None,
            })
            .await
            .context("no answer from the service")?;
        match r.map_err(anyhow::Error::msg)? {
            0 => println!("nothing sent"),
            1 => println!("1 file sent"),
            n => println!("{n} files sent"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn no_files_named_opens_the_chooser() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("a.txt"), "x").unwrap();
        let pick = |d: &str| ClientMsg::SendPick {
            seq: 1,
            device: d.into(),
            parent: String::new(),
        };
        assert_eq!(messages(&words("Pixel"), t.path()), Ok(vec![pick("Pixel")]));
        assert_eq!(messages(&words("-"), t.path()), Ok(vec![pick("")]));
        assert_eq!(messages(&[], t.path()), Ok(vec![pick("")]));
        let m = messages(&words("p1 a.txt https://example.org/"), t.path()).unwrap();
        let urls: Vec<&str> = m
            .iter()
            .map(|m| match m {
                ClientMsg::Share { device, url, .. } if device == "p1" => url.as_str(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(urls[0].starts_with("file:///") && urls[0].ends_with("/a.txt"));
        assert_eq!(urls[1], "https://example.org/");
        assert!(messages(&words("p1 missing.txt"), t.path()).is_err());
    }
}
