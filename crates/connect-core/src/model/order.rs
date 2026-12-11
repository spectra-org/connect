//! The order the menu, the window, the lock and the default device follow.
//! At runtime: the main device (`Device::main`, picked in the window or
//! with `spectra-connect main`) first, then the most recently in reach (in
//! reach now, then by `seen`, newest first), then by name. `[connect]
//! devices` overrides it when it names a device: each entry a device's name
//! (any case) or id, `"*"` the rest by name; a paired device no entry names
//! is left out, and the main device is ignored.

use std::cmp::Reverse;

use super::Device;

/// The default `[connect] devices`: every paired device, in the runtime order.
pub fn all() -> Vec<String> {
    vec!["*".into()]
}

/// Whether `order` names a device, so it overrides the runtime order.
pub fn configured(order: &[String]) -> bool {
    order.iter().any(|e| e.trim() != "*")
}

/// Whether `entry` names `d`.
fn names(entry: &str, d: &Device) -> bool {
    let e = entry.trim();
    d.id == e || d.name.eq_ignore_ascii_case(e)
}

/// The runtime order's key: main, then in reach, then last seen, then name.
fn rank(d: &Device) -> (bool, bool, Reverse<i64>, String) {
    (
        !d.main,
        !d.reachable,
        Reverse(d.seen),
        d.name.to_lowercase(),
    )
}

/// The paired devices in the order.
pub fn paired<'a>(devices: &'a [Device], order: &[String]) -> Vec<&'a Device> {
    let mut by_name: Vec<&Device> = devices.iter().filter(|d| d.paired).collect();
    if !configured(order) {
        by_name.sort_by_key(|d| rank(d));
        return by_name;
    }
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

    fn o(o: &[&str]) -> Vec<String> {
        o.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn runtime_main_first_then_most_recently_in_reach_then_name() {
        let mut ds = vec![
            d("t", "Tablet", true),
            d("p", "Pixel 8", true),
            d("w", "work laptop", true),
            d("a", "Alpha", true),
            d("x", "Stranger", false),
        ];
        // Pixel and Alpha in reach; Tablet seen later than the laptop.
        ds[1].reachable = true;
        ds[3].reachable = true;
        ds[0].seen = 2000;
        ds[2].seen = 1000;
        assert_eq!(ids(&paired(&ds, &all())), ["a", "p", "t", "w"]);
        ds[2].main = true;
        assert_eq!(
            ids(&paired(&ds, &all())),
            ["w", "a", "p", "t"],
            "the main device first, even away"
        );
        assert_eq!(
            ids(&paired(&ds, &[])),
            ["w", "a", "p", "t"],
            "[] names none"
        );
        let mut v = ds.clone();
        sort(&mut v, &all());
        let got: Vec<&str> = v.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(got, ["w", "a", "p", "t", "x"], "strangers last");
    }

    #[test]
    fn a_configured_order_wins_and_ignores_the_main_device() {
        let mut ds = [
            d("t", "Tablet", true),
            d("p", "Pixel 8", true),
            d("w", "work laptop", true),
            d("x", "Stranger", false),
        ];
        ds[0].main = true;
        assert!(!configured(&all()) && !configured(&[]) && configured(&o(&["p", "*"])));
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
        assert_eq!(
            ids(&paired(&ds, &o(&["Stranger", "p", "*"]))),
            ["p", "t", "w"]
        );
        let mut v = ds.to_vec();
        sort(&mut v, &o(&["work laptop"]));
        let names: Vec<&str> = v.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(names, ["w", "p", "t", "x"]);
    }
}
