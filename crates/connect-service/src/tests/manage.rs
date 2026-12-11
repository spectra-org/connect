//! What the window manages: plugin switches, refresh, forwarded
//! notifications, and an away device's remembered plugins and charge.

use spectra_connect_core::model::Pairing;
use spectra_connect_core::protocol::{ClientMsg, Role, ServerMsg};

use super::bus::bus_or_skip;
use super::service::{WAIT, client, done, start, start_with, state_now, state_where, stop};
use crate::fake::{Fake, FakeDevice};

#[spectra_rt::test]
async fn plugins_switch_and_refresh() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let (mut l, s) = client(&r, Role::Host).await;
    assert!(s.devices[0].has.ring && s.devices[0].can.notifications);
    l.send(&ClientMsg::Plugins {
        seq: 2,
        device: "pixel".into(),
    })
    .await
    .unwrap();
    let list = l
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Plugins {
                seq: 2, plugins, ..
            } => Some(plugins),
            _ => None,
        })
        .await
        .unwrap();
    assert_eq!(list[0].id, "kdeconnect_battery", "the window's order");
    assert!(list.iter().all(|p| p.enabled && p.loaded));
    let set = |plugin: &str, enabled| ClientMsg::SetPlugin {
        seq: 3,
        device: "p1".into(),
        plugin: plugin.into(),
        enabled,
    };
    assert_eq!(done(&mut l, set("kdeconnect_findmyphone", false)).await, "");
    let s = state_where(&mut l, |s| !s.devices[0].can.ring).await;
    assert!(s.devices[0].has.ring, "still supported");
    let e = done(&mut l, set("kdeconnect_nope", false)).await;
    assert!(e.contains("no plugin"), "{e}");
    assert_eq!(done(&mut l, ClientMsg::Refresh { seq: 4 }).await, "");
    let calls = fake.calls();
    assert!(calls.contains(&"plugin p1 kdeconnect_findmyphone false".to_string()));
    assert!(calls.contains(&"refresh".to_string()));
    stop(l, r).await;
}

#[spectra_rt::test]
async fn forwarded_notifications_only_for_the_app_and_cli() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    let mut d = FakeDevice::phone("p1", "Pixel");
    d.notifications = vec![["n1".into(), "Chat".into(), "Mara".into(), "Friday?".into()]];
    fake.add(d).await;
    let r = start(&bus).await;
    let (mut host, _) = client(&r, Role::Host).await;
    let ask = ClientMsg::Notifications {
        seq: 5,
        device: String::new(),
    };
    let e = done(&mut host, ask.clone()).await;
    assert!(e.contains("not for a host"), "{e}");
    let (mut app, _) = client(&r, Role::App).await;
    app.send(&ask).await.unwrap();
    let n = app
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Notifications {
                seq: 5,
                notifications,
                ..
            } => Some(notifications),
            _ => None,
        })
        .await
        .unwrap();
    assert_eq!(
        (n[0].app.as_str(), n[0].title.as_str(), n[0].text.as_str()),
        ("Chat", "Mara", "Friday?")
    );
    stop(host, r).await;
}

#[spectra_rt::test]
async fn an_away_device_keeps_what_it_had_and_pairing_shows_the_key() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let mut tab = FakeDevice::phone("t1", "Tab");
    tab.paired = false;
    fake.add(tab).await;
    let r = start(&bus).await;
    let (mut l, _) = client(&r, Role::Cli).await;
    fake.reachable("p1", false).await;
    let s = state_where(&mut l, |s| !s.devices[0].reachable).await;
    let p = &s.devices[0];
    assert!(!p.can.ping && p.has.ping, "away: can't, but has");
    assert_eq!(p.last_battery.map(|b| b.charge), Some(80));
    assert!(p.seen > 0);
    let pair = ClientMsg::Pair {
        seq: 6,
        device: "tab".into(),
    };
    assert_eq!(done(&mut l, pair).await, "");
    let s = state_where(&mut l, |s| s.devices[1].pairing == Pairing::Requested).await;
    assert_eq!(s.devices[1].key, "4F2A91C7");
    stop(l, r).await;
}

#[spectra_rt::test]
async fn the_main_device_leads_the_order_and_is_the_default() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("a1", "Alpha")).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let (mut l, s) = client(&r, Role::Cli).await;
    let ids = |s: &spectra_connect_core::model::ConnectState| -> Vec<String> {
        s.devices.iter().map(|d| d.id.clone()).collect()
    };
    assert_eq!(ids(&s), ["a1", "p1"], "both in reach: by name");
    assert!(!s.order_set && s.devices.iter().all(|d| !d.main));
    let set = |d: &str| ClientMsg::SetMain {
        seq: 2,
        device: d.into(),
    };
    assert_eq!(done(&mut l, set("pixel")).await, "");
    let s = state_now(&r, |s| s.devices[0].id == "p1").await;
    assert!(s.devices[0].main && !s.devices[1].main);
    // The default device is the main one while in reach.
    assert_eq!(
        done(
            &mut l,
            ClientMsg::Ring {
                seq: 3,
                device: String::new()
            }
        )
        .await,
        ""
    );
    assert!(
        fake.calls().contains(&"ring p1".to_string()),
        "{:?}",
        fake.calls()
    );
    let kept = std::fs::read_to_string(r.dir.path().join("devices.json")).unwrap();
    assert!(kept.contains(r#""main":"p1""#), "{kept}");
    assert!(done(&mut l, set("nope")).await.contains("no device"));
    assert_eq!(done(&mut l, set("")).await, "", "none");
    let s = state_now(&r, |s| s.devices.iter().all(|d| !d.main)).await;
    assert_eq!(ids(&s), ["a1", "p1"]);
    stop(l, r).await;
}

#[spectra_rt::test]
async fn a_configured_order_wins_and_refuses_a_main_device() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("a1", "Alpha")).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let config = spectra_connect_core::Config {
        devices: vec!["pixel".into(), "*".into()],
        ..Default::default()
    };
    let r = start_with(&bus, config).await;
    let (mut l, s) = client(&r, Role::Cli).await;
    assert!(s.order_set);
    assert_eq!(s.devices[0].id, "p1");
    let e = done(
        &mut l,
        ClientMsg::SetMain {
            seq: 2,
            device: "alpha".into(),
        },
    )
    .await;
    assert!(e.contains("[connect] devices"), "{e}");
    stop(l, r).await;
}
