//! The phone's contacts as KDE Connect's contacts plugin keeps them: one
//! vCard per contact in `<data>/kpeoplevcard/kdeconnect-<device id>/`
//! (plugins/contacts/contactsplugin.h). Only the name and numbers are read.

use std::path::Path;

use spectra_connect_core::model::Contact;

/// Every contact of a device, by name; none when it never synced them.
pub fn read(root: &Path, device: &str) -> Vec<Contact> {
    let dir = root.join(format!("kdeconnect-{device}"));
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<Contact> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "vcf" || x == "vcard"))
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .flat_map(|t| parse(&t))
        .collect();
    out.sort_by_key(|c| c.name.to_lowercase());
    out
}

/// The cards in a vCard text: `FN` and every `TEL` (folded lines joined).
pub fn parse(text: &str) -> Vec<Contact> {
    let mut lines: Vec<String> = Vec::new();
    for l in text.lines() {
        match (
            l.strip_prefix(' ').or_else(|| l.strip_prefix('\t')),
            lines.last_mut(),
        ) {
            (Some(more), Some(last)) => last.push_str(more),
            _ => lines.push(l.to_owned()),
        }
    }
    let mut out = Vec::new();
    let mut cur: Option<Contact> = None;
    for l in lines {
        let Some((key, value)) = l.split_once(':') else {
            continue;
        };
        let name = key.split(';').next().unwrap_or("").to_ascii_uppercase();
        match name.as_str() {
            "BEGIN" if value.eq_ignore_ascii_case("VCARD") => cur = Some(Contact::default()),
            "END" => {
                if let Some(c) = cur.take().filter(|c| !c.numbers.is_empty()) {
                    out.push(c);
                }
            }
            "FN" => {
                if let Some(c) = &mut cur {
                    c.name = unescape(value);
                }
            }
            "TEL" => {
                if let Some(c) = &mut cur {
                    let n = value.trim().trim_start_matches("tel:").to_owned();
                    if !n.is_empty() {
                        c.numbers.push(n);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\\\", "\\")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_numbers() {
        let t = "BEGIN:VCARD\r\nVERSION:2.1\r\nFN:Mara Lind\r\n qvist\r\nTEL;CELL:+49 170 1234567\r\nTEL;TYPE=HOME:tel:030 123\r\nEND:VCARD\r\nBEGIN:VCARD\r\nFN:No number\r\nEND:VCARD\r\nBEGIN:VCARD\nFN:Tom\\, B.\nTEL:0171 1\nEND:VCARD\n";
        let c = parse(t);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].name, "Mara Lindqvist");
        assert_eq!(c[0].numbers, ["+49 170 1234567", "030 123"]);
        assert_eq!(c[1].name, "Tom, B.");
    }

    #[test]
    fn a_device_s_folder() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().join("kdeconnect-p1");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("1.vcf"), "BEGIN:VCARD\nFN:zed\nTEL:1\nEND:VCARD\n").unwrap();
        std::fs::write(d.join("2.vcard"), "BEGIN:VCARD\nFN:Ann\nTEL:2\nEND:VCARD\n").unwrap();
        std::fs::write(d.join("x.txt"), "BEGIN:VCARD\nFN:No\nTEL:3\nEND:VCARD\n").unwrap();
        let names: Vec<String> = read(t.path(), "p1").into_iter().map(|c| c.name).collect();
        assert_eq!(names, ["Ann", "zed"]);
        assert!(read(t.path(), "p2").is_empty());
    }
}
