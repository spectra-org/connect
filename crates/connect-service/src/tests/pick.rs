//! `send_pick`: the fake file chooser portal and the fake kdeconnectd on a
//! private bus; each picked file goes to `shareUrl`, a cancel sends nothing.

use spectra_connect_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_servicekit::link::Link;

use super::bus::bus_or_skip;
use super::service::{WAIT, client, done, start, state_where, stop};
use crate::fake::{Answer, Asked, Fake, FakeDevice, FakePortal};

fn pick(seq: u64, device: &str) -> ClientMsg {
    ClientMsg::SendPick {
        seq,
        device: device.into(),
        parent: String::new(),
    }
}

/// `sent`'s count, or `done`'s error.
async fn answer(l: &mut Link, m: ClientMsg) -> Result<u32, String> {
    let seq = m.seq();
    l.send(&m).await.unwrap();
    l.within(WAIT, |r: ServerMsg| match r {
        ServerMsg::Sent { seq: s, count, .. } if s == seq => Some(Ok(count)),
        ServerMsg::Done { seq: s, error } if s == seq => Some(Err(error)),
        _ => None,
    })
    .await
    .expect("an answer")
}

#[spectra_rt::test]
async fn picked_files_go_to_the_device_and_a_cancel_sends_nothing() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel 8")).await;
    let a = "file:///home/me/a%20b.jpg".to_owned();
    let b = "file:///home/me/c.pdf".to_owned();
    let portal = FakePortal::start(&bus.address, Answer::Uris(vec![a.clone(), b.clone()])).await;
    let r = start(&bus).await;
    let (mut l, _) = client(&r, Role::Host).await;
    assert_eq!(answer(&mut l, pick(1, "")).await, Ok(2));
    assert_eq!(
        fake.calls(),
        [format!("share p1 {a}"), format!("share p1 {b}")]
    );
    assert_eq!(
        portal.asked(),
        [Asked {
            method: "OpenFile".into(),
            title: "Send to Pixel 8".into(),
            multiple: true,
            ..Asked::default()
        }]
    );
    portal.answer(Answer::Cancel);
    assert_eq!(answer(&mut l, pick(2, "Pixel")).await, Ok(0));
    assert_eq!(fake.calls().len(), 2, "a cancel sends nothing");
    fake.reachable("p1", false).await;
    state_where(&mut l, |s| !s.devices[0].reachable).await;
    let e = answer(&mut l, pick(3, "p1")).await.unwrap_err();
    assert_eq!(e, "Pixel 8 is not in reach");
    assert_eq!(portal.asked().len(), 2, "no chooser for a device away");
    stop(l, r).await;
}

#[spectra_rt::test]
async fn an_open_chooser_blocks_nothing_and_no_portal_is_an_error() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let (mut l, _) = client(&r, Role::App).await;
    let e = answer(&mut l, pick(1, "")).await.unwrap_err();
    assert!(e.starts_with("no file chooser"), "{e}");
    let _portal = FakePortal::start(&bus.address, Answer::Never).await;
    l.send(&pick(2, "")).await.unwrap();
    let ping = ClientMsg::Ping {
        seq: 3,
        device: String::new(),
        message: String::new(),
    };
    assert_eq!(done(&mut l, ping).await, "", "the client goes on");
    assert_eq!(fake.calls(), ["ping p1 "]);
    stop(l, r).await;
}
