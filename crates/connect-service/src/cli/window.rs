//! `app [open|toggle|close|quit] [device] [--page <page>]` and `messages
//! [device]`: the window on a device and page (the service tells it,
//! `show`), then the kit's qsapp verb.

use anyhow::bail;
use spectra_connect_core::protocol::{ClientMsg, PAGES};
use spectra_servicekit::link::Link;

use super::{app, command, dev};

/// The words after the command: the device, the page, and the qsapp words.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Words {
    pub device: Option<String>,
    pub page: Option<String>,
    pub rest: Vec<String>,
}

pub(super) fn words(args: &[String]) -> anyhow::Result<Words> {
    let mut w = Words::default();
    let mut it = args.iter().cloned();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--qs" | "--shell-dir" => {
                w.rest.push(a);
                w.rest.extend(it.next());
            }
            "--page" => {
                let Some(p) = it.next() else {
                    bail!("--page needs one of {}", PAGES.join(", "));
                };
                if !PAGES.contains(&p.as_str()) {
                    bail!("no page {p:?} ({})", PAGES.join(", "));
                }
                w.page = Some(p);
            }
            "open" | "toggle" | "close" | "quit" => w.rest.push(a),
            _ if w.device.is_none() => w.device = Some(a),
            _ => bail!("one device at most ({a:?})"),
        }
    }
    Ok(w)
}

/// `app …` without a device or page needs no service (`app quit` least of all).
pub fn app_alone(args: &[String]) -> Option<anyhow::Result<()>> {
    match words(args) {
        Ok(w) if w.device.is_none() && w.page.is_none() => {
            Some(spectra_qsapp::Args::parse(w.rest).and_then(app::run))
        }
        Ok(_) => None,
        Err(e) => Some(Err(e)),
    }
}

/// `page`: the page `messages` opens on (empty for `app`).
pub(super) async fn window(link: &mut Link, args: &[String], page: &str) -> anyhow::Result<()> {
    let mut w = words(args)?;
    if !page.is_empty() {
        w.page = Some(page.into());
    }
    if w.device.is_some() || w.page.is_some() {
        command(
            link,
            ClientMsg::Show {
                seq: 1,
                device: dev(w.device.as_ref()),
                page: w.page.unwrap_or_default(),
            },
        )
        .await?;
    }
    app::run(spectra_qsapp::Args::parse(w.rest)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: &str) -> Vec<String> {
        t.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn device_page_and_the_window_s_words() {
        assert_eq!(
            words(&s("open pixel --page settings --shell-dir /x")).unwrap(),
            Words {
                device: Some("pixel".into()),
                page: Some("settings".into()),
                rest: s("open --shell-dir /x"),
            }
        );
        assert_eq!(words(&[]).unwrap(), Words::default());
        assert!(words(&s("--page nope")).is_err());
        assert!(words(&s("a b")).is_err());
    }
}
