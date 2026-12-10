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
