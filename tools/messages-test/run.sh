#!/usr/bin/env bash
# Runs the messages window's model tests in qs, off-screen and isolated (no
# Wayland, D-Bus or service): sms.js (names, merging, rows, times) and the
# Messages singleton fed the service's messages as the window gets them
# (conversations, sms, done), with made-up data only.
# nix develop -c tools/messages-test/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
qs=${QS:-$(command -v qs || true)}
[ -n "$qs" ] || {
    echo "run.sh: qs not found (run in nix develop or set QS)" >&2
    exit 1
}
rt=$(mktemp -d "${TMPDIR:-/tmp}/spectra-connect-messages.XXXXXX")
trap 'rm -r "$rt"' EXIT
mkdir -p "$rt/cfg"
cp "$here/shell.qml" "$rt/cfg/"
cp -rL "$here/../../shell" "$rt/cfg/shell"
chmod -R u+w "$rt/cfg"
log=$(env -i HOME="$rt" PATH="$PATH" XDG_RUNTIME_DIR="$rt" SPECTRA_SOCKET="$rt/none" QT_QPA_PLATFORM=offscreen \
    timeout 30 "$qs" -p "$rt/cfg/shell.qml" 2>&1) || true
grep -E "MESSAGES|ERROR|TypeError|ReferenceError|SyntaxError" <<<"$log" | sed 's/.*MESSAGES/MESSAGES/'
grep -q "MESSAGES OK" <<<"$log"
