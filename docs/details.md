# Spectra Connect: details

For contributors and for setups beyond the README: how it works now, the CLI, and where the code is. The decision is the shell's 170 ([shell: docs/decisions](https://github.com/spectra-org/shell/tree/master/docs/decisions)).

- `crates/connect-core` (`spectra-connect-core`): the model (devices, battery, network, commands, storage, SMS, contacts), the config (`connect.toml`), the protocol, paths and how to start the service. No runtime, no D-Bus: what every client (the shell's connect-client, Files) builds on.
- `crates/connect-service` (`spectra-connect`): the kdeconnectd adapter (`src/kdeconnect/`: reading, actions, storage, SMS, signals), the socket service (`src/service/`: clients, commands, the SMS cache with unread and seen, contacts), the CLI (`src/cli/`, the window's launcher in `cli/app.rs`), and for the tests a fake kdeconnectd (`src/fake/`) and a private bus (`src/tests/bus.rs`).
- `shell/`: the Connect window, its own Quickshell process (`connect-app.qml`): `modules/connect/` the data (ConnectLink: the socket as role `app`; Devices: the devices, pages and pairing; devices.js: pure helpers; Messages: the Messages page's model; sms.js: pure helpers; ConnectApp: open, close, IPC), `designs/minimal/connect/` the looks. The kit's QML comes in through `links.txt` (`tools/kit-link`; the package copies it in).
- `tools/gallery/render.sh <outdir> [style|all] [Pages]`: the window off-screen with made-up data (PNGs to compare with the shell's mockups Connect.dc.html, CW1, and Phone.dc.html, PS1). `tools/messages-test/run.sh`: the models' probe (Messages and Devices) in qs (also the flake check `messages-test`).
- `nix/`: the package and the home-manager module (`programs.spectra.connect`).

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
- Several devices: the state lists the paired ones in the `devices` order first (names or ids, `"*"` the rest by name), and a command without a device goes to the first one in reach in it. What an away device offers (`supportedPlugins`), when it was last in reach and its last charge are kept in `connect/devices.json` (kdeconnectd forgets them while it is away).
- Plugin switches go to kdeconnectd's per-device plugin config (`setPluginEnabled`, it reloads the device's plugins); there is no per-device name (a device names itself) and which apps forward notifications is set on the device.
- The config is read on each command (`devices`, `sms.messages`): a change applies without a restart.

## CLI

`spectra-connect help` lists it: `status [--json]`, `watch`, `ping`, `ring`, `send <device> [file|url]...` (none named: the file chooser through the portal, several files at once; prints how many were sent), `text`, `run`, `pair` (prints the key, waits up to 30 s for the other side), `unpair`, `accept`, `reject`, `sms list|read|send`, `mount`, `unmount`, `plugins`, `plugin <device> <id> on|off`, `notifications`, `refresh`, `messages [device]`, `app [open|toggle|close|quit] [device] [--page <page>]`, `quit`. A device is a name, an id or the start of either; `-` is the default.

## Not yet

- Answering or dismissing a forwarded notification from the Notifications page (kdeconnectd has `sendReply` and `dismiss`); opening Files right at a device's storage (Files lists it under Places).
- MMS attachments (listed as placeholders, not fetched: `requestAttachment` and `attachmentReceived`), sending pictures, the phone's notifications (kdeconnectd posts them to the notification server itself).
