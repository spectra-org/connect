use super::*;
use crate::model::{Battery, Device};

#[test]
fn client_messages_read_with_defaults() {
    let m: ClientMsg = serde_json::from_str(r#"{"type":"hello","role":"host"}"#).unwrap();
    assert_eq!(
        m,
        ClientMsg::Hello {
            client: String::new(),
            role: Role::Host
        }
    );
    let m: ClientMsg = serde_json::from_str(r#"{"type":"ping","seq":4}"#).unwrap();
    assert_eq!(m.seq(), 4);
    assert!(!m.is_sms());
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"send_sms","seq":2,"to":["+4912"],"text":"hi"}"#).unwrap();
    assert!(m.is_sms());
    assert_eq!(
        m,
        ClientMsg::SendSms {
            seq: 2,
            device: String::new(),
            thread: None,
            to: vec!["+4912".into()],
            text: "hi".into()
        }
    );
}

#[test]
fn state_round_trips_and_leaves_out_what_is_unknown() {
    let s = ServerMsg::State {
        state: ConnectState {
            order_set: false,
            decorations: String::new(),
            available: true,
            devices: vec![Device {
                id: "a".into(),
                name: "Pixel".into(),
                kind: "phone".into(),
                battery: Some(Battery {
                    charge: 80,
                    charging: true,
                }),
                ..Default::default()
            }],
        },
    };
    let line = serde_json::to_string(&s).unwrap();
    assert!(
        line.contains(r#""battery":{"charge":80,"charging":true}"#),
        "{line}"
    );
    assert!(!line.contains("network"), "{line}");
    assert_eq!(serde_json::from_str::<ServerMsg>(&line).unwrap(), s);
    let done = serde_json::to_string(&ServerMsg::Done {
        seq: 1,
        error: String::new(),
    })
    .unwrap();
    assert_eq!(done, r#"{"type":"done","seq":1}"#);
}

#[test]
fn only_a_host_is_kept_from_sms() {
    assert!(Role::App.sees_sms() && Role::Cli.sees_sms());
    assert!(!Role::Host.sees_sms());
}

#[test]
fn the_window_and_files_messages() {
    let m: ClientMsg = serde_json::from_str(r#"{"type":"mount","seq":3,"device":"p1"}"#).unwrap();
    assert_eq!((m.seq(), m.is_sms()), (3, false));
    let m: ClientMsg = serde_json::from_str(r#"{"type":"seen","seq":4,"thread":7}"#).unwrap();
    assert!(m.is_sms(), "which conversation was read is private");
    let m: ClientMsg = serde_json::from_str(r#"{"type":"contacts"}"#).unwrap();
    assert!(m.is_sms());
    let m: ClientMsg = serde_json::from_str(r#"{"type":"show","device":"Pixel"}"#).unwrap();
    assert!(!m.is_sms());
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"send_pick","seq":5,"device":"p1"}"#).unwrap();
    assert_eq!(
        m,
        ClientMsg::SendPick {
            seq: 5,
            device: "p1".into(),
            parent: String::new()
        }
    );
    assert!(!m.is_private(), "a host may send files");
    let s = ServerMsg::Sent {
        seq: 5,
        device: "p1".into(),
        count: 2,
    };
    assert_eq!(
        serde_json::to_string(&s).unwrap(),
        r#"{"type":"sent","seq":5,"device":"p1","count":2}"#
    );
    let r = ServerMsg::Received {
        device: "p1".into(),
        url: "file:///home/me/Downloads/a.jpg".into(),
        path: "/home/me/Downloads/a.jpg".into(),
    };
    assert_eq!(
        serde_json::to_string(&r).unwrap(),
        r#"{"type":"received","device":"p1","url":"file:///home/me/Downloads/a.jpg","path":"/home/me/Downloads/a.jpg"}"#
    );
    let c: ServerMsg =
        serde_json::from_str(r#"{"type":"conversations","seq":1,"device":"p","conversations":[]}"#)
            .unwrap();
    assert_eq!(
        c,
        ServerMsg::Conversations {
            seq: 1,
            device: "p".into(),
            conversations: Vec::new(),
            unread: Vec::new(),
            synced: 0
        }
    );
}

#[test]
fn storage_and_unread_in_the_state() {
    use crate::model::{Storage, StorageDir};
    let d = Device {
        id: "a".into(),
        storage: Some(Storage {
            mounted: true,
            mount_point: "/run/user/1000/a".into(),
            dirs: vec![StorageDir {
                path: "/run/user/1000/a/storage/emulated/0".into(),
                name: "Internal storage".into(),
            }],
            error: String::new(),
        }),
        unread: 2,
        ..Default::default()
    };
    let line = serde_json::to_string(&d).unwrap();
    assert!(
        line.contains(r#""storage":{"mounted":true,"mount_point":"/run/user/1000/a","dirs":[{"path":"/run/user/1000/a/storage/emulated/0","name":"Internal storage"}]}"#),
        "{line}"
    );
    assert!(line.contains(r#""unread":2"#), "{line}");
    assert_eq!(serde_json::from_str::<Device>(&line).unwrap(), d);
    let none = serde_json::to_string(&Device::default()).unwrap();
    assert!(
        !none.contains("unread") && !none.contains("storage"),
        "{none}"
    );
}

#[test]
fn window_messages_read_and_notifications_are_private() {
    let m: ClientMsg = serde_json::from_str(
        r#"{"type":"set_plugin","seq":3,"device":"p","plugin":"kdeconnect_ping","enabled":false}"#,
    )
    .unwrap();
    assert_eq!(m.seq(), 3);
    assert!(!m.is_private());
    let m: ClientMsg = serde_json::from_str(r#"{"type":"refresh","seq":5}"#).unwrap();
    assert_eq!(m, ClientMsg::Refresh { seq: 5 });
    let m: ClientMsg = serde_json::from_str(r#"{"type":"notifications","seq":1}"#).unwrap();
    assert!(m.is_private() && !m.is_sms());
    let m: ClientMsg =
        serde_json::from_str(r#"{"type":"show","device":"p","page":"settings"}"#).unwrap();
    assert_eq!(
        m,
        ClientMsg::Show {
            seq: 0,
            device: "p".into(),
            page: "settings".into()
        }
    );
    let s = serde_json::to_string(&ServerMsg::Show {
        device: "p".into(),
        page: String::new(),
    })
    .unwrap();
    assert_eq!(s, r#"{"type":"show","device":"p"}"#);
}
