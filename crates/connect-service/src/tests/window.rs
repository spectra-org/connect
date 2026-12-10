//! What the messages window builds on: the conversations synced without
//! asking, unread counts (a host sees the count only), `seen`, contacts
//! and `show`.

use std::time::Duration;

use spectra_connect_core::protocol::{ClientMsg, Role, ServerMsg};

use super::bus::bus_or_skip;
use super::service::{WAIT, client, done, sms_event, start, state_now, state_where, stop};
use crate::fake::{Fake, FakeDevice, text};

#[spectra_rt::test]
async fn unread_counts_follow_the_phone_and_the_window() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    let mut p = FakeDevice::phone("p1", "Pixel");
    let mut unread = text(7, 1, 1000, "hi", "+491", true);
    unread.5 = 0;
    p.phone = vec![unread, text(8, 1, 900, "old", "+492", true)];
    fake.add(p).await;
    let r = start(&bus).await;
    let (mut host, _) = client(&r, Role::Host).await;
    // Asked of the phone at start: the count is there without a window.
    state_now(&r, |s| s.devices[0].unread == 1).await;
    let (mut app, _) = client(&r, Role::App).await;
    app.send(&ClientMsg::Conversations {
        seq: 1,
        device: String::new(),
    })
    .await
    .unwrap();
    let (unread, synced) = app
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Conversations {
                seq: 1,
                unread,
                synced,
                ..
            } => Some((unread, synced)),
            _ => None,
        })
        .await
        .unwrap();
    assert_eq!(unread, [7]);
    assert!(synced > 0, "the phone sent messages");
    let seen = |thread| ClientMsg::Seen {
        seq: 2,
        device: "p1".into(),
        thread,
    };
    assert_eq!(done(&mut host, seen(7)).await, "SMS are not for a host");
    assert_eq!(done(&mut app, seen(7)).await, "");
    state_where(&mut host, |s| s.devices[0].unread == 0).await;
    let mut new = text(8, 2, 2000, "new", "+492", true);
    new.5 = 0;
    fake.sms("p1", new, true).await;
    assert_eq!(sms_event(&mut app).await.body, "new");
    state_where(&mut host, |s| s.devices[0].unread == 1).await;
    stop(app, r).await;
}

#[spectra_rt::test]
async fn contacts_and_show_go_to_the_window() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let cards = r.dir.path().join("contacts/kdeconnect-p1");
    std::fs::create_dir_all(&cards).unwrap();
    std::fs::write(
        cards.join("a.vcf"),
        "BEGIN:VCARD\nFN:Mara\nTEL:+49 170 1234567\nEND:VCARD\n",
    )
    .unwrap();
    let (mut cli, _) = client(&r, Role::Cli).await;
    let (mut host, _) = client(&r, Role::Host).await;
    let ask = ClientMsg::Contacts {
        seq: 3,
        device: String::new(),
    };
    assert_eq!(done(&mut host, ask.clone()).await, "SMS are not for a host");
    cli.send(&ask).await.unwrap();
    let c = cli
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Contacts {
                seq: 3, contacts, ..
            } => Some(contacts),
            _ => None,
        })
        .await
        .unwrap();
    assert_eq!((c[0].name.as_str(), c[0].numbers.len()), ("Mara", 1));

    let (mut app, _) = client(&r, Role::App).await;
    let show = ClientMsg::Show {
        seq: 4,
        device: "pix".into(),
        page: "messages".into(),
    };
    assert_eq!(done(&mut cli, show).await, "");
    let shown = |m: ServerMsg| match m {
        ServerMsg::Show { device, page } => Some(format!("{device} {page}")),
        _ => None,
    };
    assert_eq!(
        app.within(WAIT, shown).await.as_deref(),
        Some("p1 messages")
    );
    assert_eq!(
        cli.within(Duration::from_millis(300), shown).await,
        None,
        "only the window"
    );
    // A window that comes later is told at once.
    let (mut late, _) = client(&r, Role::App).await;
    assert_eq!(
        late.within(WAIT, shown).await.as_deref(),
        Some("p1 messages")
    );
    stop(cli, r).await;
}
