//! How the CLI prints the state and messages.

use spectra_connect_core::model::{ConnectState, Device, Message, Pairing};

pub fn status_text(s: &ConnectState) -> String {
    if !s.available {
        return "kdeconnectd is not running\n".into();
    }
    if s.devices.is_empty() {
        return "no devices (pair one in the KDE Connect app)\n".into();
    }
    s.devices.iter().map(device_line).collect()
}

fn device_line(d: &Device) -> String {
    let mut parts = vec![if d.reachable { "in reach" } else { "away" }.to_owned()];
    parts.push(
        match (d.paired, d.pairing) {
            (_, Pairing::Incoming) => "asks to pair (spectra-connect accept|reject)",
            (_, Pairing::Requested) => "pairing asked",
            (true, _) => "paired",
            (false, _) => "not paired",
        }
        .to_owned(),
    );
    if let Some(b) = d.battery {
        let c = if b.charging { ", charging" } else { "" };
        parts.push(format!("battery {}%{c}", b.charge));
    }
    if let Some(n) = &d.network {
        parts.push(format!("{} {}/4", n.kind, n.strength));
    }
    let mut out = format!("{} ({}, {}): {}\n", d.name, d.kind, d.id, parts.join(", "));
    if d.unread > 0 {
        out.push_str(&format!("  unread conversations: {}\n", d.unread));
    }
    if let Some(s) = &d.storage {
        let names: Vec<&str> = s.dirs.iter().map(|d| d.name.as_str()).collect();
        out.push_str(&match (s.mounted, s.error.is_empty()) {
            (true, _) => format!(
                "  storage: mounted at {} ({})\n",
                s.mount_point,
                names.join(", ")
            ),
            (false, true) => "  storage: not mounted (spectra-connect mount)\n".to_owned(),
            (false, false) => format!("  storage: not mounted: {}\n", s.error),
        });
    }
    if !d.commands.is_empty() {
        let names: Vec<&str> = d.commands.iter().map(|c| c.name.as_str()).collect();
        out.push_str(&format!("  commands: {}\n", names.join(", ")));
    }
    out
}

/// `<conversation>  <with>  <newest message>`.
pub fn conversation_line(m: &Message) -> String {
    format!(
        "{}\t{}\t{}",
        m.thread,
        m.addresses.join(", "),
        one_line(&m.body)
    )
}

/// `<date> <from or ">"> <text>`.
pub fn message_line(m: &Message) -> String {
    let who = if m.kind.incoming() {
        m.addresses.first().cloned().unwrap_or_default()
    } else {
        ">".into()
    };
    format!("{}\t{who}\t{}", m.date, one_line(&m.body))
}

fn one_line(s: &str) -> String {
    s.replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_connect_core::model::Battery;

    #[test]
    fn status_lines() {
        assert_eq!(
            status_text(&ConnectState::default()),
            "kdeconnectd is not running\n"
        );
        let s = ConnectState {
            order_set: false,
            decorations: String::new(),
            available: true,
            devices: vec![Device {
                id: "p1".into(),
                name: "Pixel".into(),
                kind: "phone".into(),
                reachable: true,
                paired: true,
                battery: Some(Battery {
                    charge: 40,
                    charging: true,
                }),
                ..Default::default()
            }],
        };
        assert_eq!(
            status_text(&s),
            "Pixel (phone, p1): in reach, paired, battery 40%, charging\n"
        );
    }
}
