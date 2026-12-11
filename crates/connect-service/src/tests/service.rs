//! The service end to end: the fake kdeconnectd on a private bus, the
//! service in this process on a temp socket, clients on the socket.

use std::time::Duration;

use spectra_connect_core::Config;
use spectra_connect_core::model::ConnectState;
use spectra_connect_core::protocol::{ClientMsg, Role, ServerMsg, VERSION};
use spectra_servicekit::link::Link;

use super::bus::{PrivateBus, bus_or_skip};
use crate::fake::{Fake, FakeDevice, text};
use crate::service::{Opts, serve};

pub(super) const WAIT: Duration = Duration::from_secs(3);

pub(super) struct Running {
    pub(super) dir: tempfile::TempDir,
    // Its own thread: serve waits on signals, which is not Send.
    task: std::thread::JoinHandle<anyhow::Result<()>>,
}

pub(super) async fn start(bus: &PrivateBus) -> Running {
    start_with(bus, Config::default()).await
}

/// `start` with this config.
pub(super) async fn start_with(bus: &PrivateBus, config: Config) -> Running {
    let dir = tempfile::tempdir().unwrap();
    let opts = Opts {
        socket: dir.path().join("s"),
        bus: Some(bus.address.clone()),
        config: Some(config),
        contacts: Some(dir.path().join("contacts")),
        seen: Some(dir.path().join("seen.json")),
        memory: Some(dir.path().join("devices.json")),
    };
    let task = std::thread::spawn(move || spectra_rt::block_on(serve(opts)));
    Running { dir, task }
}

pub(super) async fn client(r: &Running, role: Role) -> (Link, ConnectState) {
    let sock = r.dir.path().join("s");
    let mut link = None;
    for _ in 0..50 {
        if let Ok(l) = Link::connect(&sock).await {
            link = Some(l);
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(50)).await;
    }
    let mut link = link.expect("the service listens");
    let v = link
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Hello { version, exe, .. } => {
                assert!(!exe.is_empty(), "hello says its executable (108)");
                Some(version)
            }
            _ => None,
        })
        .await;
    assert_eq!(v, Some(VERSION));
    link.send(&ClientMsg::Hello {
        client: "test".into(),
        role,
    })
    .await
    .unwrap();
    let s = state(&mut link).await;
    (link, s)
}

pub(super) async fn state(l: &mut Link) -> ConnectState {
    l.within(WAIT, |m: ServerMsg| match m {
        ServerMsg::State { state } => Some(state),
        _ => None,
    })
    .await
    .expect("a state")
}

/// The next state that `ok` takes.
pub(super) async fn state_where(l: &mut Link, ok: impl Fn(&ConnectState) -> bool) -> ConnectState {
    l.within(WAIT, |m: ServerMsg| match m {
        ServerMsg::State { state } if ok(&state) => Some(state),
        _ => None,
    })
    .await
    .expect("that state within 3 s")
}

pub(super) async fn done(l: &mut Link, m: ClientMsg) -> String {
    let seq = m.seq();
    l.send(&m).await.unwrap();
    l.within(WAIT, |r: ServerMsg| match r {
        ServerMsg::Done { seq: s, error } if s == seq => Some(error),
        _ => None,
    })
    .await
    .expect("done")
}

pub(super) async fn stop(mut l: Link, r: Running) {
    l.send(&ClientMsg::Quit).await.unwrap();
    let bye = l
        .within(WAIT, |m: ServerMsg| (m == ServerMsg::Bye).then_some(()))
        .await;
    assert_eq!(bye, Some(()));
    for _ in 0..60 {
        if r.task.is_finished() {
            return r.task.join().unwrap().unwrap();
        }
        spectra_rt::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the service did not stop");
}

#[spectra_rt::test]
async fn follows_kdeconnectd_coming_and_changing() {
    let bus = bus_or_skip!();
    let r = start(&bus).await;
    let (mut l, s) = client(&r, Role::Host).await;
    assert!(!s.available, "no kdeconnectd yet");
    let fake = Fake::start(&bus.address).await;
    state_where(&mut l, |s| s.available).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let s = state_where(&mut l, |s| s.devices.len() == 1).await;
    assert_eq!(s.devices[0].battery.unwrap().charge, 80);
    fake.battery("p1", 12, true).await;
    let s = state_where(&mut l, |s| {
        s.devices[0].battery.is_some_and(|b| b.charge == 12)
    })
    .await;
    assert!(s.devices[0].battery.unwrap().charging);
    fake.reachable("p1", false).await;
    let s = state_where(&mut l, |s| !s.devices[0].reachable).await;
    assert_eq!(s.devices[0].battery, None, "plugins unloaded");
    drop(fake);
    state_where(&mut l, |s| !s.available).await;
    stop(l, r).await;
}

#[spectra_rt::test]
async fn commands_go_to_the_named_or_default_device() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let (mut l, s) = client(&r, Role::Host).await;
    assert_eq!(s.devices[0].name, "Pixel");
    let ping = |device: &str, message: &str| ClientMsg::Ping {
        seq: 1,
        device: device.into(),
        message: message.into(),
    };
    assert_eq!(done(&mut l, ping("", "hi")).await, "");
    assert_eq!(done(&mut l, ping("pix", "")).await, "");
    let e = done(&mut l, ping("nope", "")).await;
    assert!(e.contains("no device"), "{e}");
    let ring = ClientMsg::Ring {
        seq: 2,
        device: String::new(),
    };
    assert_eq!(done(&mut l, ring).await, "");
    let share = ClientMsg::Share {
        seq: 3,
        device: "p1".into(),
        url: "https://example.org".into(),
    };
    assert_eq!(done(&mut l, share).await, "");
    let run = |c: &str| ClientMsg::Run {
        seq: 4,
        device: String::new(),
        command: c.into(),
    };
    assert_eq!(done(&mut l, run("lock")).await, "");
    let e = done(&mut l, run("reboot")).await;
    assert!(e.contains("no command \"reboot\" (Lock)"), "{e}");
    assert_eq!(
        fake.calls(),
        [
            "ping p1 hi",
            "ping p1 ",
            "ring p1",
            "share p1 https://example.org",
            "run p1 k1"
        ]
    );
    fake.reachable("p1", false).await;
    state_where(&mut l, |s| !s.devices[0].reachable).await;
    let e = done(&mut l, ping("", "")).await;
    assert_eq!(e, "Pixel is not in reach");
    stop(l, r).await;
}

#[spectra_rt::test]
async fn a_pairing_request_is_answered() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let (mut l, _) = client(&r, Role::Cli).await;
    let accept = ClientMsg::Accept {
        seq: 5,
        device: "p1".into(),
    };
    assert_eq!(
        done(&mut l, accept.clone()).await,
        "Pixel does not ask to pair"
    );
    fake.pair_request("p1").await;
    state_where(&mut l, |s| {
        s.devices[0].pairing == spectra_connect_core::model::Pairing::Incoming
    })
    .await;
    assert_eq!(done(&mut l, accept).await, "");
    state_where(&mut l, |s| s.devices[0].paired).await;
    assert_eq!(fake.calls(), ["accept p1"]);
    stop(l, r).await;
}

#[spectra_rt::test]
async fn sms_reach_the_app_never_a_host() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    fake.sms("p1", text(7, 1, 1000, "first", "+491", true), false)
        .await;
    fake.sms("p1", text(7, 2, 2000, "second", "+491", false), false)
        .await;
    let r = start(&bus).await;
    let (mut host, _) = client(&r, Role::Host).await;
    let (mut app, _) = client(&r, Role::App).await;
    let list = ClientMsg::Conversations {
        seq: 6,
        device: String::new(),
    };
    assert_eq!(
        done(&mut host, list.clone()).await,
        "SMS are not for a host"
    );
    app.send(&list).await.unwrap();
    let first = app
        .within(WAIT, |m: ServerMsg| match m {
            ServerMsg::Conversations {
                seq: 6,
                conversations,
                ..
            } => Some(conversations),
            _ => None,
        })
        .await
        .unwrap();
    // The service asked the phone for its conversations once the SMS plugin
    // was there: each one's newest message.
    let bodies: Vec<&str> = first.iter().map(|m| m.body.as_str()).collect();
    assert_eq!(bodies, ["second"]);
    app.send(&ClientMsg::Messages {
        seq: 7,
        device: "p1".into(),
        thread: 7,
        skip: 0,
        count: 10,
    })
    .await
    .unwrap();
    let mut bodies = Vec::new();
    while let Some(m) = app
        .within(Duration::from_millis(500), |m: ServerMsg| match m {
            ServerMsg::Sms { message, .. } => Some(message.body),
            _ => None,
        })
        .await
    {
        bodies.push(m);
    }
    assert_eq!(bodies, ["first"], "second was known already");
    let send = ClientMsg::SendSms {
        seq: 8,
        device: String::new(),
        thread: Some(7),
        to: Vec::new(),
        text: "ok".into(),
    };
    assert_eq!(done(&mut app, send).await, "");
    fake.sms("p1", text(7, 3, 3000, "new one", "+491", true), true)
        .await;
    assert_eq!(sms_event(&mut app).await.body, "new one");
    let leaked = host
        .within(Duration::from_millis(300), |m: ServerMsg| match m {
            ServerMsg::Sms { .. }
            | ServerMsg::Conversations { .. }
            | ServerMsg::Messages { .. } => Some(()),
            _ => None,
        })
        .await;
    assert_eq!(leaked, None, "a host never sees a message");
    assert_eq!(fake.calls(), ["reply p1 7 ok (0 attachments)"]);
    stop(app, r).await;
}

pub(super) async fn sms_event(l: &mut Link) -> spectra_connect_core::model::Message {
    l.within(WAIT, |m: ServerMsg| match m {
        ServerMsg::Sms { message, .. } => Some(message),
        _ => None,
    })
    .await
    .expect("an sms")
}

#[spectra_rt::test]
async fn one_service_per_socket() {
    let bus = bus_or_skip!();
    let r = start(&bus).await;
    let (l, _) = client(&r, Role::Cli).await;
    let opts = Opts {
        socket: r.dir.path().join("s"),
        bus: Some(bus.address.clone()),
        config: None,
        contacts: None,
        seen: None,
        memory: None,
    };
    let second = std::thread::spawn(move || spectra_rt::block_on(serve(opts)));
    spectra_rt::time::sleep(Duration::from_millis(2500)).await;
    assert!(second.is_finished(), "the second returns");
    second.join().unwrap().unwrap();
    stop(l, r).await;
}

/// The state as a new client sees it, once `ok` takes it (asked again
/// every 50 ms for 3 s): for checks after a `done`, which skips the states
/// that came before it.
pub(super) async fn state_now(r: &Running, ok: impl Fn(&ConnectState) -> bool) -> ConnectState {
    for _ in 0..60 {
        let (_, s) = client(r, Role::Cli).await;
        if ok(&s) {
            return s;
        }
        spectra_rt::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("that state within 3 s");
}
