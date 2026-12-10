//! What Files builds on: the phone's storage (mount, unmount, its folders in
//! the state) and files the phone sent (`received`), for every role.

use std::time::Duration;

use spectra_connect_core::protocol::{ClientMsg, Role, ServerMsg};

use super::bus::bus_or_skip;
use super::service::{client, done, start, state_now, state_where, stop};
use crate::fake::{Fake, FakeDevice};

#[spectra_rt::test]
async fn storage_mounts_and_shows_its_folders() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let (mut l, s) = client(&r, Role::Host).await;
    let d = &s.devices[0];
    assert!(d.can.browse);
    let st = d.storage.clone().expect("the SFTP plugin is loaded");
    assert!(!st.mounted && st.dirs.is_empty());
    assert_eq!(st.mount_point, "/run/user/test/p1");
    let mount = ClientMsg::Mount {
        seq: 1,
        device: String::new(),
    };
    assert_eq!(done(&mut l, mount.clone()).await, "");
    let s = state_now(&r, |s| {
        s.devices[0].storage.as_ref().is_some_and(|s| s.mounted)
    })
    .await;
    let dirs: Vec<(String, String)> = s.devices[0]
        .storage
        .as_ref()
        .unwrap()
        .dirs
        .iter()
        .map(|d| (d.path.clone(), d.name.clone()))
        .collect();
    assert_eq!(
        dirs,
        [
            (
                "/run/user/test/p1/storage/0000-0000".to_owned(),
                "SD card".to_owned()
            ),
            (
                "/run/user/test/p1/storage/emulated/0".to_owned(),
                "Internal storage".to_owned()
            ),
        ]
    );
    let unmount = ClientMsg::Unmount {
        seq: 2,
        device: "p1".into(),
    };
    assert_eq!(done(&mut l, unmount).await, "");
    state_now(&r, |s| {
        s.devices[0].storage.as_ref().is_some_and(|s| !s.mounted)
    })
    .await;
    fake.with_device("p1", |d| d.mount_fails = Some("ssh refused".into()));
    assert_eq!(done(&mut l, mount.clone()).await, "ssh refused");
    let s = state_now(&r, |s| {
        s.devices[0]
            .storage
            .as_ref()
            .is_some_and(|s| s.error == "ssh refused")
    })
    .await;
    assert!(!s.devices[0].storage.as_ref().unwrap().mounted);
    assert_eq!(fake.calls(), ["mount p1", "unmount p1", "mount p1"]);
    fake.reachable("p1", false).await;
    state_where(&mut l, |s| s.devices[0].storage.is_none()).await;
    let e = done(&mut l, mount).await;
    assert_eq!(e, "Pixel is not in reach");
    stop(l, r).await;
}

#[spectra_rt::test]
async fn a_received_file_reaches_every_client() {
    let bus = bus_or_skip!();
    let fake = Fake::start(&bus.address).await;
    fake.add(FakeDevice::phone("p1", "Pixel")).await;
    let r = start(&bus).await;
    let (mut host, _) = client(&r, Role::Host).await;
    let (mut app, _) = client(&r, Role::App).await;
    fake.received("p1", "file:///home/me/Downloads/IMG%201.jpg")
        .await;
    fake.received("p1", "https://example.org/").await;
    for l in [&mut host, &mut app] {
        let mut got = Vec::new();
        while let Some(m) = l
            .within(Duration::from_millis(500), |m: ServerMsg| match m {
                ServerMsg::Received { device, url, path } => Some((device, url, path)),
                _ => None,
            })
            .await
        {
            got.push(m);
        }
        assert_eq!(
            got,
            [
                (
                    "p1".to_owned(),
                    "file:///home/me/Downloads/IMG%201.jpg".to_owned(),
                    "/home/me/Downloads/IMG 1.jpg".to_owned()
                ),
                (
                    "p1".to_owned(),
                    "https://example.org/".to_owned(),
                    String::new()
                ),
            ]
        );
    }
    stop(app, r).await;
}
