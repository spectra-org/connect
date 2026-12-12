# Spectra Connect

Your phone or another device on the desktop through [KDE Connect](https://kdeconnect.kde.org): its battery and network, ping and find my phone, files and links sent to it, its own commands, pairing and SMS. It is a client of the running `kdeconnectd` (over D-Bus), not a new KDE Connect: the phone keeps the official KDE Connect app, pairing and encryption stay in kdeconnectd. It works on its own or with the [Spectra shell](https://github.com/spectra-org/shell).

| What | Supported |
| --- | --- |
| Devices | several at once: name, kind, in reach, paired, their order (the main device, picked in Settings or with `spectra-connect main`, first; then the most recently in reach; `devices` in the config overrides it); pairing (the key, accept, reject), pair, unpair; what an away one offers, when it was last seen and its last charge |
| State | battery and charging, cellular network and strength |
| Actions | ping, find my phone, send files and links, text to the clipboard, the phone's commands |
| Window | Connect: a device sidebar and a page per device (Overview, Messages, Files, Commands, Notifications, Settings), pairing |
| Settings | the main device, each device's KDE Connect plugins on or off, its forwarded notifications, look for devices again |
| SMS | the Messages page: conversations, messages, send to a conversation or new numbers, unread counts, contacts' names |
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

Then `spectra-connect status`, `spectra-connect ping -`, `spectra-connect send - photo.jpg`, `spectra-connect app open`, `spectra-connect messages`.

Settings go under `programs.spectra.connect.settings` or in `~/.config/spectra/connect.toml` (`devices`: optional, a fixed order of the devices instead of the runtime one; `[sms] messages`; `[menu]` and `[bar]` for Spectra's connect menu and bar entry). Everything it does, the CLI and how it works inside: `docs/details.md`; the socket protocol: `docs/protocol.md`.

## How it works now

- `spectra-connect serve` (the user unit `spectra-connect`) follows kdeconnectd on the session bus: every kdeconnectd signal reads the state again; SMS come as they arrive. It never starts kdeconnectd itself.
- Clients talk to it over `$XDG_RUNTIME_DIR/spectra-connect.sock` (line JSON, `docs/protocol.md`). The CLI and the window start it when none runs. Spectra's daemon connects as a `host`: devices, their state and the unread count, never a message.
- Once a phone's SMS plugin is there, the service asks it for its conversations, so the unread count (conversations whose newest message is unread and was not shown in the window) is there without a window.
- The Connect window (`spectra-connect app open [device] [--page <page>]`, shell decision 175's CW1): its own Quickshell process; a sidebar of the devices (Paired with their charge, in the order: the main device, then the most recently in reach; In reach, not paired; "Pair a new device…"; under 900 px only the glyphs) and the shown device's page: a header (glyph, name, status, network, charge) and the tabs Overview (its actions, battery, mobile network, storage), Messages (only with SMS), Files ("Browse in Files" mounts it, Files lists it under Places; "Send file…" opens the desktop's file chooser through the XDG portal and sends what is picked), Commands (the device's own, Run), Notifications (what it forwarded that kdeconnectd still holds) and Settings (Main device, its plugins on or off, its name, the key, Unpair). A stranger in reach shows a Pair page: Pair, both sides show the key, 30 s for the other side (Cancel), then it moves to Paired on Overview; a request from another device is a banner (key, Accept, Reject) over any page. An away device: last seen, its last known charge, its actions off (what it offers is kept from when it was in reach: `devices.json` in the state dir). Keys: `j`/`k` devices, `1`–`6` tabs, Esc closes; the Messages page keeps its own keys (below; `1`–`6` leave it).
- The Messages page (`spectra-connect messages [device]`, decision 170's PS1): two panes (the conversations with search, the thread with day separators and the compose field), a status line with the phone, when it last synced and the keys. Keyboard first: `j`/`k` or the arrows move through the conversations, `g`/`G` the first and last, `/` searches, `i` or Enter writes (Enter sends, Shift+Enter a new line, Esc leaves the field), Ctrl+N a new message, `r` asks the phone again, Esc closes. Names come from KDE Connect's synced contacts. A message stays "sending…" until it is on the phone; one kdeconnectd refused says why and is sent again on a click. MMS parts show as placeholders (not fetched yet). Under 880 px one pane: the list, then the thread.
- The kdeconnectd adapter is a library of its own, `spectra-kdeconnect` (`crates/kdeconnect`): the service uses it, and so does [Files](https://github.com/spectra-org/files) when no connect service runs (shell decision 179: phones in Places, Send to phone and the phone's storage straight from kdeconnectd, e.g. on KDE Plasma). Messages and the Connect window need the service.
- The phone's storage: `spectra-connect mount -` (or the `mount` command, for Files) has kdeconnectd mount it with sshfs; the state shows where and the phone's folders. Files the phone sends come to every client as `received`.

## Licence

GPL-3.0-only (`LICENSE`). Shared code comes from the [kit](https://github.com/spectra-org/kit). The D-Bus names and signatures follow KDE Connect 26.08 (GPL-2.0-or-later); no KDE Connect code is in this repo.
