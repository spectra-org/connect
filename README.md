# Spectra Connect

Your phone or another device on the desktop through [KDE Connect](https://kdeconnect.kde.org): its battery and network, ping and find my phone, files and links sent to it, its own commands, pairing and SMS. It is a client of the running `kdeconnectd` (over D-Bus), not a new KDE Connect: the phone keeps the official KDE Connect app, pairing and encryption stay in kdeconnectd. It works on its own or with the [Spectra shell](https://github.com/spectra-org/shell).

| What | Supported |
| --- | --- |
| Devices | name, kind, in reach, paired; pairing requests (accept, reject), pair, unpair |
| State | battery and charging, cellular network and strength |
| Actions | ping, find my phone, send files and links, text to the clipboard, the phone's commands |
| SMS | a messages window: conversations, messages, send to a conversation or new numbers, unread counts, contacts' names |
| Files | mount the phone's storage (KDE Connect's SFTP), files received from the phone |

## Install

```nix
# flake.nix
inputs.spectra-connect.url = "github:spectra-org/connect";

# NixOS: kdeconnectd and its ports
programs.kdeconnect.enable = true;

# home-manager
imports = [ inputs.spectra-connect.homeManagerModules.default ];
programs.spectra.connect.enable = true;
```

Then `spectra-connect status`, `spectra-connect ping -`, `spectra-connect send - photo.jpg`, `spectra-connect messages`.

Settings go under `programs.spectra.connect.settings` or in `~/.config/spectra/connect.toml` (`device`: the default device; `[sms] messages`). Everything it does, the CLI and how it works inside: `docs/details.md`; the socket protocol: `docs/protocol.md`.

## How it works now

- `spectra-connect serve` (the user unit `spectra-connect`) follows kdeconnectd on the session bus: every kdeconnectd signal reads the state again; SMS come as they arrive. It never starts kdeconnectd itself.
- Clients talk to it over `$XDG_RUNTIME_DIR/spectra-connect.sock` (line JSON, `docs/protocol.md`). The CLI and the window start it when none runs. Spectra's daemon connects as a `host`: devices, their state and the unread count, never a message.
- Once a phone's SMS plugin is there, the service asks it for its conversations, so the unread count (conversations whose newest message is unread and was not shown in the window) is there without a window.
- The messages window (`spectra-connect messages [device]`, decision 170's PS1): its own Quickshell process, two panes (the conversations with search, the thread with day separators and the compose field), a status line with the phone, when it last synced and the keys. Keyboard first: `j`/`k` or the arrows move through the conversations, `g`/`G` the first and last, `/` searches, `i` or Enter writes (Enter sends, Shift+Enter a new line, Esc leaves the field), Ctrl+N a new message, `r` asks the phone again, Esc closes. Names come from KDE Connect's synced contacts. A message stays "sending…" until it is on the phone; one kdeconnectd refused says why and is sent again on a click. MMS parts show as placeholders (not fetched yet). Under 880 px one pane: the list, then the thread.
- The phone's storage: `spectra-connect mount -` (or the `mount` command, for Files) has kdeconnectd mount it with sshfs; the state shows where and the phone's folders. Files the phone sends come to every client as `received`.

## Licence

GPL-3.0-only (`LICENSE`). Shared code comes from the [kit](https://github.com/spectra-org/kit). The D-Bus names and signatures follow KDE Connect 26.08 (GPL-2.0-or-later); no KDE Connect code is in this repo.
