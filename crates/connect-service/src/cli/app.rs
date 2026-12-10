//! `spectra-connect messages [device]` and `app open|toggle|close|quit`: the
//! messages window is its own Quickshell process, `qs -p <app dir>/connect-app.qml`
//! (shell in the repo, share/spectra-connect/shell in the package), asked
//! over IPC target `connectapp` or started detached (the kit's spectra-qsapp,
//! as files and music).

use anyhow::Context;
use spectra_connect_core::paths::{self, env};

pub const SPEC: spectra_qsapp::Spec = spectra_qsapp::Spec {
    name: "messages window",
    entry: "connect-app.qml",
    target: "connectapp",
    shell_id: "spectra-connect",
    shell_dir_env: "SPECTRA_CONNECT_SHELL_DIR",
    beside: &["../share/spectra-connect/shell", "../../shell"],
    fallback: "shell",
    service_env: "SPECTRA_CONNECT",
};

/// Runs the window's verb; its output goes to `connect/app.log` in the state dir.
pub fn run(args: spectra_qsapp::Args) -> anyhow::Result<()> {
    let log = paths::state_dir(&env)
        .context("HOME is unset; set XDG_STATE_HOME")?
        .join("app.log");
    spectra_qsapp::command(&SPEC, args, &log)
}
