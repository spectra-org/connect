# Spectra Connect: details

For contributors and for setups beyond the README: how it works now, the CLI, and where the code is. The decision is the shell's 170 ([shell: docs/decisions](https://github.com/spectra-org/shell/tree/master/docs/decisions)).

- `crates/connect-core` (`spectra-connect-core`): the model (devices, battery, network, commands, storage, SMS, contacts), the config (`connect.toml`), the protocol, paths and how to start the service. No runtime, no D-Bus: what every client (the shell's connect-client, Files) builds on.
- `crates/connect-service` (`spectra-connect`): the kdeconnectd adapter (`src/kdeconnect/`: reading, actions, storage, SMS, signals), the socket service (`src/service/`: clients, commands, the SMS cache with unread and seen, contacts), the CLI (`src/cli/`, the window's launcher in `cli/app.rs`), and for the tests a fake kdeconnectd (`src/fake/`) and a private bus (`src/tests/bus.rs`).
- `shell/`: the Connect window, its own Quickshell process (`connect-app.qml`): `modules/connect/` the data (ConnectLink: the socket as role `app`; Devices: the devices, pages and pairing; devices.js: pure helpers; Messages: the Messages page's model; sms.js: pure helpers; ConnectApp: open, close, IPC), `designs/minimal/connect/` the looks. The kit's QML comes in through `links.txt` (`tools/kit-link`; the package copies it in).
- `tools/gallery/render.sh <outdir> [style|all] [Pages]`: the window off-screen with made-up data (PNGs to compare with the shell's mockups Connect.dc.html, CW1, and Phone.dc.html, PS1). `tools/messages-test/run.sh`: the models' probe (Messages and Devices) in qs (also the flake check `messages-test`).
- `nix/`: the package and the home-manager module (`programs.spectra.connect`).

## What it supports

| What | Supported |
| --- | --- |
| Devices | several at once: name, kind, in reach, paired, their order (the main device, picked in Settings or with `spectra-connect main`, first; then the most recently in reach; `devices` in the config overrides it); pairing (the key, accept, reject), pair, unpair; what an away one offers, when it was last seen and its last charge |
| State | battery and charging, cellular network and strength |
| Actions | ping, find my phone, send files and links, text to the clipboard, the phone's commands |
| Window | Connect: a device sidebar and a page per device (Overview, Messages, Files, Commands, Notifications, Settings), pairing |
| Settings | the main device, each device's KDE Connect plugins on or off, its forwarded notifications, look for devices again |
| SMS | the Messages page: conversations, messages, send to a conversation or new numbers, unread counts, contacts' names |
| Files | mount the phone's storage (KDE Connect's SFTP), files received from the phone |


## How it works now

- One service per session, `spectra-connect serve`: socket `$XDG_RUNTIME_DIR/spectra-connect.sock` (or `<SPECTRA_SOCKET>-connect`), log `connect/service.log` in the state dir when the CLI or the window started it. Under home-manager it is the user unit `spectra-connect`. It runs until stopped (`spectra-connect quit`).
- It reads kdeconnectd on the session bus (`org.kde.kdeconnect`): the daemon's `devices`, each device's properties and loaded plugins, and the battery, connectivity_report, remotecommands and sftp plugins' properties. It never starts kdeconnectd by D-Bus activation: it asks `NameHasOwner` first and shows `available: false` while none runs.
- kdeconnectd sends no PropertiesChanged; every change has a signal of its own. The service listens to all of kdeconnectd's signals and its name's owner, and reads the whole state again 50 ms after a burst; clients get it when it changed. The share plugin's `shareReceived` goes to every client as `received`.
- SMS: kdeconnectd's conversations adaptor fills its cache only once asked (`requestAllConversationThreads`): the service asks once a device's SMS plugin loads (again after it was gone). Its messages arrive as `conversationCreated` / `conversationUpdated` signals, which the service passes on as `sms` and keeps (per device and conversation) to answer `messages` at once and to count unread conversations. kdeconnectd cannot mark a message read on the phone, so what the window showed is kept by the service (`seen`, `connect/seen.json`: thread ids and dates).
- Contacts: the names come from the vCards KDE Connect's contacts plugin writes (`$XDG_DATA_HOME/kpeoplevcard/kdeconnect-<id>/`), read on each `contacts`.
- Storage: `mount` calls the sftp plugin's `mountAndWait` (kdeconnectd runs sshfs under `$XDG_RUNTIME_DIR/<id>` and waits for it), then reads the state again; `getDirectories` names the phone's storages once mounted.
- Actions (`ping`, `ring`, `share`, `text`, `run`, pairing, `mount`) are checked against the state first (paired, in reach, plugin loaded) for a clear error; then one D-Bus call each.
- `send_pick` asks the session's file chooser portal (`org.freedesktop.portal.FileChooser.OpenFile`, `multiple`, title "Send to <device>", the Request/`Response` flow; whichever backend the portal config names, e.g. Spectra Files') on the bus kdeconnectd is on, on a task of its own so the client's other commands and states go on while the chooser is open; then `shareUrl` for each picked `file://` URI. Cancel sends nothing (`sent` with `count` 0).
- The window: `spectra-connect app open [device] [--page <page>]` (and `messages [device]`, the Messages page) tells the service the device and page (`show`, kept for windows that connect later), then asks a running window over Quickshell IPC (`connectapp`) or starts one detached (the kit's qsapp; log `connect/app.log`). In the shell the same window opens through the global `spectra:messages` (ConnectApp, the kit's AppWindowState). Closing hides it; `spectra-connect app quit` ends it.
- Several devices: the state lists the paired ones first in the order (`model/order.rs`): the main device (one at a time, picked in the window's Settings or with `spectra-connect main <device|none>`, kept in `connect/devices.json`), then the most recently in reach (in reach now, then by when last seen), then by name; `devices` in the config, when it names a device, sets a fixed order instead (names or ids, `"*"` the rest by name; `state.order_set`, and `set_main` is refused). A command without a device goes to the first one in reach in the order. What an away device offers (`supportedPlugins`), when it was last in reach and its last charge are kept in `connect/devices.json` (kdeconnectd forgets them while it is away).
- Plugin switches go to kdeconnectd's per-device plugin config (`setPluginEnabled`, it reloads the device's plugins); there is no per-device name (a device names itself) and which apps forward notifications is set on the device.
- The config is read on each command (`devices`, `sms.messages`): a change applies without a restart.

## The window and Messages


- `spectra-connect serve` (the user unit `spectra-connect`) follows kdeconnectd on the session bus: every kdeconnectd signal reads the state again; SMS come as they arrive. It never starts kdeconnectd itself.
- Clients talk to it over `$XDG_RUNTIME_DIR/spectra-connect.sock` (line JSON, `docs/protocol.md`). The CLI and the window start it when none runs. Spectra's daemon connects as a `host`: devices, their state and the unread count, never a message.
- Once a phone's SMS plugin is there, the service asks it for its conversations, so the unread count (conversations whose newest message is unread and was not shown in the window) is there without a window.
- The Connect window (`spectra-connect app open [device] [--page <page>]`, shell decision 175's CW1): its own Quickshell process; a sidebar of the devices (Paired with their charge, in the order: the main device, then the most recently in reach; In reach, not paired; "Pair a new device…"; under 900 px only the glyphs) and the shown device's page: a header (glyph, name, status, network, charge) and the tabs Overview (its actions, battery, mobile network, storage), Messages (only with SMS), Files ("Browse in Files" mounts it, Files lists it under Places; "Send file…" opens the desktop's file chooser through the XDG portal and sends what is picked), Commands (the device's own, Run), Notifications (what it forwarded that kdeconnectd still holds) and Settings (Main device, its plugins on or off, its name, the key, Unpair). A stranger in reach shows a Pair page: Pair, both sides show the key, 30 s for the other side (Cancel), then it moves to Paired on Overview; a request from another device is a banner (key, Accept, Reject) over any page. An away device: last seen, its last known charge, its actions off (what it offers is kept from when it was in reach: `devices.json` in the state dir). Keys: `j`/`k` devices, `1`–`6` tabs, Esc closes; the Messages page keeps its own keys (below; `1`–`6` leave it).
- The Messages page (`spectra-connect messages [device]`, decision 170's PS1): two panes (the conversations with search, the thread with day separators and the compose field), a status line with the phone, when it last synced and the keys. Keyboard first: `j`/`k` or the arrows move through the conversations, `g`/`G` the first and last, `/` searches, `i` or Enter writes (Enter sends, Shift+Enter a new line, Esc leaves the field), Ctrl+N a new message, `r` asks the phone again, Esc closes. Names come from KDE Connect's synced contacts. A message stays "sending…" until it is on the phone; one kdeconnectd refused says why and is sent again on a click. MMS parts show as placeholders (not fetched yet). Under 880 px one pane: the list, then the thread.
- The kdeconnectd adapter is a library of its own, `spectra-kdeconnect` (`crates/kdeconnect`): the service uses it, and so does [Files](https://github.com/spectra-org/files) when no connect service runs (shell decision 179: phones in Places, Send to phone and the phone's storage straight from kdeconnectd, e.g. on KDE Plasma). Messages and the Connect window need the service.
- The phone's storage: `spectra-connect mount -` (or the `mount` command, for Files) has kdeconnectd mount it with sshfs; the state shows where and the phone's folders. Files the phone sends come to every client as `received`.


## CLI

`spectra-connect help` lists it: `status [--json]`, `watch`, `ping`, `ring`, `send <device> [file|url]...` (none named: the file chooser through the portal, several files at once; prints how many were sent), `text`, `run`, `pair` (prints the key, waits up to 30 s for the other side), `unpair`, `accept`, `reject`, `sms list|read|send`, `mount`, `unmount`, `plugins`, `plugin <device> <id> on|off`, `notifications`, `refresh`, `messages [device]`, `app [open|toggle|close|quit] [device] [--page <page>]`, `quit`. A device is a name, an id or the start of either; `-` is the default.

## Not yet

- Answering or dismissing a forwarded notification from the Notifications page (kdeconnectd has `sendReply` and `dismiss`); opening Files right at a device's storage (Files lists it under Places).
- MMS attachments (listed as placeholders, not fetched: `requestAttachment` and `attachmentReceived`), sending pictures, the phone's notifications (kdeconnectd posts them to the notification server itself).
