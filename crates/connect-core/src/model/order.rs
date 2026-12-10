//! `[connect] devices`: the order the menu, the window, the lock and the
//! default device follow. Each entry a device's name (any case) or id;
//! `"*"` the rest by name. A paired device no entry names is left out.

use super::Device;

/// The default order: every paired device by name.
pub fn all() -> Vec<String> {
    vec!["*".into()]
}

/// Whether `entry` names `d`.
fn names(entry: &str, d: &Device) -> bool {
    let e = entry.trim();
    d.id == e || d.name.eq_ignore_ascii_case(e)
}

/// The paired devices in the order.
pub fn paired<'a>(devices: &'a [Device], order: &[String]) -> Vec<&'a Device> {
    let mut by_name: Vec<&Device> = devices.iter().filter(|d| d.paired).collect();
    by_name.sort_by_key(|d| d.name.to_lowercase());
    let named = |d: &Device| order.iter().any(|e| e.trim() != "*" && names(e, d));
    let mut out: Vec<&Device> = Vec::new();
    for e in order {
        if e.trim() == "*" {
            let rest: Vec<&Device> = by_name
                .iter()
                .filter(|d| !named(d) && !out.iter().any(|o| o.id == d.id))
                .copied()
                .collect();
            out.extend(rest);
        } else if let Some(d) = by_name.iter().find(|d| names(e, d))
            && !out.iter().any(|o| o.id == d.id)
        {
            out.push(d);
        }
    }
    out
}

/// The devices as a client lists them: the paired ones in the order, then
/// the rest (paired ones the order leaves out, then the others) by name.
pub fn sort(devices: &mut [Device], order: &[String]) {
    let first: Vec<String> = paired(devices, order)
        .iter()
        .map(|d| d.id.clone())
        .collect();
    let rank = |d: &Device| {
        let at = first.iter().position(|id| id == &d.id);
        (at.is_none(), at, !d.paired, d.name.to_lowercase())
    };
    devices.sort_by_key(rank);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(id: &str, name: &str, paired: bool) -> Device {
        Device {
            id: id.into(),
            name: name.into(),
            paired,
            ..Default::default()
        }
    }

    fn ids(ds: &[&Device]) -> Vec<String> {
        ds.iter().map(|d| d.id.clone()).collect()
    }

    #[test]
    fn named_first_then_the_rest_by_name_strangers_never() {
        let ds = [
            d("t", "Tablet", true),
            d("p", "Pixel 8", true),
            d("w", "work laptop", true),
            d("x", "Stranger", false),
        ];
        let o = |o: &[&str]| o.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(ids(&paired(&ds, &all())), ["p", "t", "w"]);
        assert_eq!(
            ids(&paired(&ds, &o(&["work laptop", "*"]))),
            ["w", "p", "t"]
        );
        assert_eq!(ids(&paired(&ds, &o(&["*", "p"]))), ["t", "w", "p"]);
        assert_eq!(
            ids(&paired(&ds, &o(&["t", "pixel 8"]))),
            ["t", "p"],
            "by id or name; the rest left out"
        );
        assert_eq!(ids(&paired(&ds, &o(&["Stranger", "*"]))), ["p", "t", "w"]);
        assert!(paired(&ds, &[]).is_empty());
        let mut v = ds.to_vec();
        sort(&mut v, &o(&["work laptop"]));
        let names: Vec<&str> = v.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(names, ["w", "p", "t", "x"]);
    }
}
