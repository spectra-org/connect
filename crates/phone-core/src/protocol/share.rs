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
}
