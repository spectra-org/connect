//! What `share` sends: a link as it is, a file as a `file://` URL.
//! kdeconnectd sends a file only for a `file://` URL; a bare path would go
//! to the phone as a link.

use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// Schemes taken as links without `//`.
const BARE: &[&str] = &["mailto", "tel", "sms", "geo"];

/// The URL to share for `arg`: a URL (`https://…`, `mailto:…`) unchanged,
/// else a file, relative to `cwd`, which must exist.
pub fn target(arg: &str, cwd: &Path) -> Result<String, String> {
    if is_url(arg) {
        return Ok(arg.to_owned());
    }
    let p = cwd.join(arg);
    if !p.exists() {
        return Err(format!("no such file: {}", p.display()));
    }
    Ok(file_url(&p))
}

fn is_url(s: &str) -> bool {
    let Some((scheme, rest)) = s.split_once(':') else {
        return false;
    };
    let ok = scheme
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    ok && (rest.starts_with("//") || BARE.contains(&scheme.to_ascii_lowercase().as_str()))
}

/// `file://` and the absolute path, percent-encoded (RFC 3986: all but the
/// unreserved characters and `/`).
pub fn file_url(p: &Path) -> String {
    let mut s = String::from("file://");
    for &b in p.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~') {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

/// The local path a received share names: a `file://` URL decoded, a bare
/// absolute path as it is (kdeconnectd's text shares), else empty (a link).
pub fn local_path(url: &str) -> String {
    if url.starts_with('/') {
        return url.to_owned();
    }
    let Some(rest) = url.strip_prefix("file://") else {
        return String::new();
    };
    // file://host/path: only the local host.
    let path = match rest.find('/') {
        Some(0) => rest,
        Some(i) if &rest[..i] == "localhost" => &rest[i..],
        _ => return String::new(),
    };
    let b = path.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2]))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_stay_files_become_file_urls() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("a b#ä.txt"), "x").unwrap();
        assert_eq!(
            target("https://example.org/x?y", t.path()).unwrap(),
            "https://example.org/x?y"
        );
        assert_eq!(target("mailto:a@b.c", t.path()).unwrap(), "mailto:a@b.c");
        let u = target("a b#ä.txt", t.path()).unwrap();
        assert!(u.starts_with("file:///"), "{u}");
        assert!(u.ends_with("/a%20b%23%C3%A4.txt"), "{u}");
        assert!(
            target("missing:file", t.path())
                .unwrap_err()
                .contains("no such file")
        );
    }

    #[test]
    fn a_received_url_names_its_local_file() {
        assert_eq!(
            local_path("file:///home/me/Downloads/a%20b%23%C3%A4.txt"),
            "/home/me/Downloads/a b#ä.txt"
        );
        assert_eq!(local_path("file://localhost/x/y"), "/x/y");
        assert_eq!(
            local_path("/tmp/kdeconnect-abc.txt"),
            "/tmp/kdeconnect-abc.txt"
        );
        assert_eq!(local_path("https://example.org/a"), "");
        assert_eq!(local_path("file://nas/x"), "");
        assert_eq!(local_path("file:///bad%2"), "/bad%2");
    }
}
