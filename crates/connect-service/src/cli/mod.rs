//! The CLI: a client of the service like the window and the shell (role
//! `cli`). It starts the service when none runs.

pub mod app;
mod manage;
mod print;
mod send;
mod window;

use manage::{notifications, pair, plugins};
pub use window::app_alone;
use window::window;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, bail};
use spectra_connect_core::model::{ConnectState, Message};
use spectra_connect_core::paths::{self, env};
use spectra_connect_core::protocol::{ClientMsg, Role, ServerMsg};
use spectra_connect_core::{config, launch};
use spectra_servicekit::link::{Link, connect_or_start};

pub use print::status_text;

/// How long a command waits for kdeconnectd's answer.
const WAIT: Duration = Duration::from_secs(10);
/// `sms read`: messages from the phone end once none came for this long.
const QUIET: Duration = Duration::from_millis(800);
/// `pair`: how long the other side has to accept (kdeconnectd gives up then too).
const PAIR_WAIT: Duration = Duration::from_secs(30);

pub fn socket() -> anyhow::Result<PathBuf> {
    paths::socket(&env).context("no XDG_RUNTIME_DIR (or SPECTRA_SOCKET)")
}

/// The service, started when none answers; `hello` said and the first state read.
pub async fn connect() -> anyhow::Result<(Link, ConnectState)> {
    let sock = socket()?;
    let mut link = connect_or_start(&sock, || {
        let bin = launch::service_binary(&env, launch::own_dir().as_deref());
        let log = paths::state_dir(&env)
            .context("no state dir")?
            .join("service.log");
        launch::start_service(&env, &bin, &["serve"], &log)?;
        Ok(())
    })
    .await?;
    link.send(&ClientMsg::Hello {
        client: "spectra-connect".into(),
        role: Role::Cli,
    })
    .await?;
    let state = link
        .until(|m: ServerMsg| match m {
            ServerMsg::State { state } => Some(state),
            _ => None,
        })
        .await?;
    Ok((link, state))
}

/// Sends `m` (its seq 1) and waits for its `done`.
async fn command(link: &mut Link, m: ClientMsg) -> anyhow::Result<()> {
    link.send(&m).await?;
    let err = link
        .within(WAIT, |r: ServerMsg| match r {
            ServerMsg::Done { seq: 1, error } => Some(error),
            _ => None,
        })
        .await
        .context("no answer from the service")?;
    if !err.is_empty() {
        bail!("{err}");
    }
    Ok(())
}

/// `-` or empty: the default device.
fn dev(a: Option<&String>) -> String {
    match a.map(String::as_str) {
        None | Some("-") => String::new(),
        Some(d) => d.to_owned(),
    }
}

pub async fn run(cmd: &str, args: &[String]) -> anyhow::Result<()> {
    let (mut link, state) = connect().await?;
    let d = || dev(args.first());
    let rest = || args.get(1..).unwrap_or_default().join(" ");
    let order = || {
        config::load(&config::source(&env))
            .unwrap_or_default()
            .devices
    };
    let msg = match cmd {
        "status" => {
            if args.first().is_some_and(|a| a == "--json") {
                println!("{}", serde_json::to_string(&state)?);
            } else {
                print!("{}", status_text(&state));
            }
            return Ok(());
        }
        "watch" => return watch(&mut link, &state).await,
        "quit" => return link.send(&ClientMsg::Quit).await,
        "ping" => ClientMsg::Ping {
            seq: 1,
            device: d(),
            message: rest(),
        },
        "ring" => ClientMsg::Ring {
            seq: 1,
            device: d(),
        },
        "send" => return send::send(&mut link, args).await,
        "text" => ClientMsg::Text {
            seq: 1,
            device: d(),
            text: rest(),
        },
        "run" => {
            if args.len() < 2 {
                let dv = state.find(&d(), &order()).map_err(anyhow::Error::msg)?;
                for c in &dv.commands {
                    println!("{}\t{}", c.name, c.command);
                }
                return Ok(());
            }
            ClientMsg::Run {
                seq: 1,
                device: d(),
                command: rest(),
            }
        }
        "pair" => return pair(&mut link, &state, &d(), &order()).await,
        "accept" => ClientMsg::Accept {
            seq: 1,
            device: d(),
        },
        "reject" => ClientMsg::Reject {
            seq: 1,
            device: d(),
        },
        "unpair" => ClientMsg::Unpair {
            seq: 1,
            device: d(),
        },
        "sms" => return sms(&mut link, args).await,
        "mount" => ClientMsg::Mount {
            seq: 1,
            device: d(),
        },
        "unmount" => ClientMsg::Unmount {
            seq: 1,
            device: d(),
        },
        "messages" => return window(&mut link, args, "messages").await,
        "app" => return window(&mut link, args, "").await,
        "plugins" => return plugins(&mut link, &d()).await,
        "plugin" => {
            let (Some(plugin), Some(on)) = (args.get(1), args.get(2)) else {
                bail!("plugin <device> <id> on|off");
            };
            let enabled = match on.as_str() {
                "on" => true,
                "off" => false,
                _ => bail!("plugin <device> <id> on|off"),
            };
            let plugin = if plugin.starts_with("kdeconnect_") {
                plugin.clone()
            } else {
                format!("kdeconnect_{plugin}")
            };
            ClientMsg::SetPlugin {
                seq: 1,
                device: d(),
                plugin,
                enabled,
            }
        }
        "main" => match main_msg(args)? {
            Some(m) => m,
            None => {
                println!("{}", main_text(&state));
                return Ok(());
            }
        },
        "refresh" => ClientMsg::Refresh { seq: 1 },
        "notifications" => return notifications(&mut link, &d()).await,
        _ => bail!("unknown command {cmd:?} (spectra-connect help)"),
    };
    command(&mut link, msg).await
}

async fn watch(link: &mut Link, first: &ConnectState) -> anyhow::Result<()> {
    println!(
        "{}",
        serde_json::to_string(&ServerMsg::State {
            state: first.clone()
        })?
    );
    loop {
        let m: ServerMsg = link.until(Some).await?;
        println!("{}", serde_json::to_string(&m)?);
        if m == ServerMsg::Bye {
            return Ok(());
        }
    }
}

async fn sms(link: &mut Link, args: &[String]) -> anyhow::Result<()> {
    let sub = args.first().map(String::as_str).unwrap_or("");
    let device = dev(args.get(1));
    match sub {
        "list" => {
            link.send(&ClientMsg::Conversations { seq: 1, device })
                .await?;
            let mut list = link
                .within(WAIT, |m: ServerMsg| match m {
                    ServerMsg::Conversations {
                        seq: 1,
                        conversations,
                        ..
                    } => Some(conversations),
                    ServerMsg::Done { seq: 1, error } => {
                        eprintln!("spectra-connect: {error}");
                        Some(Vec::new())
                    }
                    _ => None,
                })
                .await
                .context("no answer from the service")?;
            // Newer ones the phone sends meanwhile.
            while let Some(m) = link
                .within(QUIET, |m: ServerMsg| match m {
                    ServerMsg::Sms { message, .. } => Some(message),
                    _ => None,
                })
                .await
            {
                list.retain(|x| x.thread != m.thread || x.date > m.date);
                if !list.iter().any(|x| x.thread == m.thread) {
                    list.push(m);
                }
            }
            list.sort_by_key(|a| std::cmp::Reverse(a.date));
            for m in &list {
                println!("{}", print::conversation_line(m));
            }
            Ok(())
        }
        "read" => {
            let thread: i64 = args
                .get(2)
                .context("sms read <device> <conversation> [count]")?
                .parse()
                .context("the conversation is its number (sms list)")?;
            let count: u32 = args.get(3).map(|c| c.parse()).transpose()?.unwrap_or(0);
            link.send(&ClientMsg::Messages {
                seq: 1,
                device,
                thread,
                skip: 0,
                count,
            })
            .await?;
            let mut got: Vec<Message> = link
                .within(WAIT, |m: ServerMsg| match m {
                    ServerMsg::Messages {
                        seq: 1, messages, ..
                    } => Some(Ok(messages)),
                    ServerMsg::Done { seq: 1, error } => Some(Err(error)),
                    _ => None,
                })
                .await
                .context("no answer from the service")?
                .map_err(anyhow::Error::msg)?;
            while let Some(m) = link
                .within(QUIET, |m: ServerMsg| match m {
                    ServerMsg::Sms { message, .. } if message.thread == thread => Some(message),
                    _ => None,
                })
                .await
            {
                got.retain(|x| x.uid != m.uid);
                got.push(m);
            }
            got.sort_by_key(|m| (m.date, m.uid));
            if count > 0 && got.len() > count as usize {
                got.drain(..got.len() - count as usize);
            }
            for m in &got {
                println!("{}", print::message_line(m));
            }
            Ok(())
        }
        "send" => {
            let to = args
                .get(2)
                .context("sms send <device> <conversation|+number,…> <text>")?;
            let text = args.get(3..).unwrap_or_default().join(" ");
            let (thread, to) = match to.parse::<i64>() {
                Ok(t) if !to.starts_with('+') => (Some(t), Vec::new()),
                _ => (None, to.split(',').map(|s| s.trim().to_owned()).collect()),
            };
            command(
                link,
                ClientMsg::SendSms {
                    seq: 1,
                    device,
                    thread,
                    to,
                    text,
                },
            )
            .await
        }
        _ => bail!("sms list|read|send (spectra-connect help)"),
    }
}

/// `main <device|none>`: the `set_main` it sends; `None` without an
/// argument (print the main device).
fn main_msg(args: &[String]) -> anyhow::Result<Option<ClientMsg>> {
    let Some(a) = args.first() else {
        return Ok(None);
    };
    if args.len() > 1 || a == "-" {
        bail!("main <device|none>");
    }
    let device = if a.eq_ignore_ascii_case("none") {
        String::new()
    } else {
        a.clone()
    };
    Ok(Some(ClientMsg::SetMain { seq: 1, device }))
}

/// What `main` alone prints.
fn main_text(s: &ConnectState) -> String {
    if s.order_set {
        return "set in config ([connect] devices)".into();
    }
    s.devices
        .iter()
        .find(|d| d.main)
        .map_or("none".into(), |d| d.name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_connect_core::model::Device;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn main_takes_a_device_or_none() {
        let set = |d: &str| {
            Some(ClientMsg::SetMain {
                seq: 1,
                device: d.into(),
            })
        };
        assert_eq!(main_msg(&args(&["Pixel 8"])).unwrap(), set("Pixel 8"));
        assert_eq!(main_msg(&args(&["None"])).unwrap(), set(""));
        assert_eq!(main_msg(&args(&[])).unwrap(), None);
        assert!(main_msg(&args(&["-"])).is_err(), "no default device here");
        assert!(main_msg(&args(&["a", "b"])).is_err());
        let mut s = ConnectState::default();
        assert_eq!(main_text(&s), "none");
        s.devices.push(Device {
            name: "Pixel 8".into(),
            main: true,
            ..Default::default()
        });
        assert_eq!(main_text(&s), "Pixel 8");
        s.order_set = true;
        assert!(main_text(&s).contains("config"));
    }
}
