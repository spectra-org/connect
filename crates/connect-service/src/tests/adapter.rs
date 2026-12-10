//! The kdeconnectd adapter against the fake: what it reads, what it calls,
//! which signals it follows.

use std::time::Duration;

use spectra_connect_core::model::{Battery, MessageKind, Network, Pairing};
use spectra_rt::stream::StreamExt;

use super::bus::bus_or_skip;
use crate::fake::{Fake, FakeDevice, text};
use crate::kdeconnect::Kdc;
use crate::kdeconnect::watch::Signal;

#[spectra_rt::test]
async fn no_kdeconnectd_is_not_available() {
    let bus = bus_or_skip!();
    let k = Kdc::at(&bus.address).await.unwrap();
    let s = k.snapshot().await;
    assert!(!s.available && s.devices.is_empty());
}

#[spectra_rt::test]
async fn reads_devices_battery_network_commands() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let mut tablet = FakeDevice::phone("t1", "Tablet");
    (tablet.reachable, tablet.charge, tablet.network.1) = (false, -1, -1);
    fake.add(tablet).await;
    let k = Kdc::at(&bus.address).await.unwrap();
    let s = k.snapshot().await;
    assert!(s.available);
    let names: Vec<_> = s.devices.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["Pixel", "Tablet"]);
    let p = &s.devices[0];
    assert!(p.reachable && p.paired && p.pairing == Pairing::None);
    assert_eq!(p.kind, "phone");
    assert_eq!(
        p.battery,
        Some(Battery {
            charge: 80,
            charging: false
        })
    );
    assert_eq!(
        p.network,
        Some(Network {
            kind: "LTE".into(),
            strength: 3
        })
    );
    assert_eq!(p.commands[0].name, "Lock");
    assert!(p.can.ping && p.can.ring && p.can.share && p.can.sms && p.can.commands);
    let t = &s.devices[1];
    assert!(!t.reachable);
    assert_eq!(
        (t.battery, &t.network),
        (None, &None),
        "no plugins out of reach"
    );
    assert!(!t.can.ping);
}

#[spectra_rt::test]
async fn actions_reach_the_plugins() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let k = Kdc::at(&bus.address).await.unwrap();
    k.ping("p1", "").await.unwrap();
    k.ping("p1", "hello").await.unwrap();
    k.ring("p1").await.unwrap();
    k.share_url("p1", "file:///tmp/a%20b").await.unwrap();
    k.share_text("p1", "some text").await.unwrap();
    k.run_command("p1", "k1").await.unwrap();
    assert_eq!(
        fake.calls(),
        [
            "ping p1 ",
            "ping p1 hello",
            "ring p1",
            "share p1 file:///tmp/a%20b",
            "text p1 some text",
            "run p1 k1"
        ]
    );
    assert!(k.ring("nope").await.is_err(), "no such object");
}

#[spectra_rt::test]
async fn pairing_requests_are_seen_and_answered() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let k = Kdc::at(&bus.address).await.unwrap();
    let mut sig = k.signals().await.unwrap();
    fake.pair_request("p1").await;
    assert_eq!(next(&mut sig).await, Signal::Changed);
    let d = &k.snapshot().await.devices[0];
    assert_eq!(d.pairing, Pairing::Incoming);
    assert!(!d.paired);
    assert_eq!(d.key, "4F2A91C7", "the verification key while pairing");
    k.accept_pairing("p1").await.unwrap();
    let d = &k.snapshot().await.devices[0];
    assert!(d.paired && d.pairing == Pairing::None);
    assert_eq!(d.key, "4F2A91C7", "paired and in reach: the key stays");
    k.unpair("p1").await.unwrap();
    k.request_pairing("p1").await.unwrap();
    assert_eq!(k.snapshot().await.devices[0].pairing, Pairing::Requested);
    k.cancel_pairing("p1").await.unwrap();
    assert_eq!(
        fake.calls(),
        ["accept p1", "unpair p1", "pair p1", "reject p1"]
    );
}

#[spectra_rt::test]
async fn battery_reachability_and_restarts_are_signals() {
    let bus = bus_or_skip!();
    let k = Kdc::at(&bus.address).await.unwrap();
    let mut sig = k.signals().await.unwrap();
    let fake = Fake::start(&bus.address).await;
    assert_eq!(next(&mut sig).await, Signal::Changed, "kdeconnectd started");
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    drain(&mut sig).await;
    fake.battery("p1", 15, true).await;
    assert_eq!(next(&mut sig).await, Signal::Changed);
    assert_eq!(
        k.snapshot().await.devices[0].battery,
        Some(Battery {
            charge: 15,
            charging: true
        })
    );
    fake.reachable("p1", false).await;
    assert_eq!(next(&mut sig).await, Signal::Changed);
    drain(&mut sig).await;
    drop(fake);
    assert_eq!(next(&mut sig).await, Signal::Changed, "kdeconnectd went");
    assert!(!k.snapshot().await.available);
}

#[spectra_rt::test]
async fn conversations_messages_and_sending() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    fake.sms("p1", text(7, 1, 1000, "first", "+491", true), false)
        .await;
    fake.sms("p1", text(7, 2, 2000, "second", "+491", false), false)
        .await;
    fake.sms("p1", text(9, 3, 1500, "other", "+492", true), false)
        .await;
    let k = Kdc::at(&bus.address).await.unwrap();
    assert!(
        k.conversations("p1").await.unwrap().is_empty(),
        "not asked yet"
    );
    let mut sig = k.signals().await.unwrap();
    k.refresh_conversations("p1").await.unwrap();
    let mut got = vec![sms(next(&mut sig).await), sms(next(&mut sig).await)];
    got.sort_by_key(|m| m.thread);
    assert_eq!((got[0].thread, got[0].body.as_str()), (7, "second"));
    assert_eq!(got[0].kind, MessageKind::Sent);
    assert_eq!((got[1].thread, got[1].body.as_str()), (9, "other"));
    let mut active = k.conversations("p1").await.unwrap();
    active.sort_by_key(|m| m.thread);
    assert_eq!(active, got);
    k.request_messages("p1", 7, 0, 10).await.unwrap();
    let a = sms(next(&mut sig).await);
    let b = sms(next(&mut sig).await);
    assert_eq!((a.body.as_str(), b.body.as_str()), ("second", "first"));
    assert_eq!(b.addresses, ["+491"]);
    assert!(b.kind.incoming());
    fake.sms("p1", text(7, 4, 3000, "new", "+491", true), true)
        .await;
    assert_eq!(sms(next(&mut sig).await).body, "new");
    k.reply("p1", 7, "answer").await.unwrap();
    k.send_new("p1", &["+493".into(), "+494".into()], "hi both")
        .await
        .unwrap();
    assert_eq!(
        fake.calls(),
        [
            "reply p1 7 answer (0 attachments)",
            "send p1 +493,+494 hi both"
        ]
    );
}

async fn next(s: &mut (impl spectra_rt::stream::Stream<Item = Signal> + Unpin)) -> Signal {
    spectra_rt::time::timeout(Duration::from_secs(2), s.next())
        .await
        .expect("a signal within 2 s")
        .expect("the stream goes on")
}

/// Whatever is queued now.
async fn drain(s: &mut (impl spectra_rt::stream::Stream<Item = Signal> + Unpin)) {
    while spectra_rt::time::timeout(Duration::from_millis(100), s.next())
        .await
        .is_ok()
    {}
}

fn sms(s: Signal) -> spectra_connect_core::model::Message {
    match s {
        Signal::Sms { device, message } => {
            assert_eq!(device, "p1");
            message
        }
        other => panic!("not an sms: {other:?}"),
    }
}
