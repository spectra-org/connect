//! `spectra-phone messages [device]` and `app open|toggle|close|quit`: the
//! messages window is its own Quickshell process, `qs -p <app dir>/phone-app.qml`
//! (shell in the repo, share/spectra-phone/shell in the package), asked
//! over IPC target `phoneapp` or started detached (the kit's spectra-qsapp,
//! as files and music).

use anyhow::Context;
use spectra_phone_core::paths::{self, env};

pub const SPEC: spectra_qsapp::Spec = spectra_qsapp::Spec {
    name: "messages window",
    entry: "phone-app.qml",
    target: "phoneapp",
    shell_id: "spectra-phone",
    shell_dir_env: "SPECTRA_PHONE_SHELL_DIR",
    beside: &["../share/spectra-phone/shell", "../../shell"],
    fallback: "shell",
    service_env: "SPECTRA_PHONE",
};

/// Runs the window's verb; its output goes to `phone/app.log` in the state dir.
pub fn run(args: spectra_qsapp::Args) -> anyhow::Result<()> {
    let log = paths::state_dir(&env)
        .context("HOME is unset; set XDG_STATE_HOME")?
        .join("app.log");
    spectra_qsapp::command(&SPEC, args, &log)
}
