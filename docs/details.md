# Spectra Connect: details

For contributors and for setups beyond the README: how it works now, the CLI, and where the code is. The decision is the shell's 170 ([shell: docs/decisions](https://github.com/spectra-org/shell/tree/master/docs/decisions)).

- `crates/connect-core` (`spectra-connect-core`): the model (devices, battery, network, commands, SMS), the config (`connect.toml`), the protocol, paths and how to start the service. No runtime, no D-Bus: what every client (the shell's connect-client) builds on.
- `crates/connect-service` (`spectra-connect`): the kdeconnectd adapter (`src/kdeconnect/`: reading, actions, SMS, signals), the socket service (`src/service/`), the CLI (`src/cli/`), and for the tests a fake kdeconnectd (`src/fake/`) and a private bus (`src/tests/bus.rs`).
- `nix/`: the package and the home-manager module (`programs.spectra.connect`).

## How it works now

- One service per session, `spectra-connect serve`: socket `$XDG_RUNTIME_DIR/spectra-connect.sock` (or `<SPECTRA_SOCKET>-connect`), log `connect/service.log` in the state dir when the CLI started it. Under home-manager it is the user unit `spectra-connect`. It runs until stopped (`spectra-connect quit`).
- It reads kdeconnectd on the session bus (`org.kde.kdeconnect`): the daemon's `devices`, each device's properties and loaded plugins, and the battery, connectivity_report and remotecommands plugins' properties. It never starts kdeconnectd by D-Bus activation: it asks `NameHasOwner` first and shows `available: false` while none runs.
- kdeconnectd sends no PropertiesChanged; every change has a signal of its own. The service listens to all of kdeconnectd's signals and its name's owner, and reads the whole state again 50 ms after a burst; clients get it when it changed.
- SMS: kdeconnectd's conversations adaptor fills its cache only once asked (`requestAllConversationThreads`); its messages arrive as `conversationCreated` / `conversationUpdated` signals, which the service passes on as `sms` and keeps (per device and conversation) to answer `messages` at once.
- Actions (`ping`, `ring`, `share`, `text`, `run`, pairing) are checked against the state first (paired, in reach, plugin loaded) for a clear error; then one D-Bus call each.
- The config is read on each command (`device`, `sms.messages`): a change applies without a restart.

## CLI

`spectra-connect help` lists it: `status [--json]`, `watch`, `ping`, `ring`, `send <device> <file|url>...`, `text`, `run`, `pair`, `unpair`, `accept`, `reject`, `sms list|read|send`, `quit`. A device is a name, an id or the start of either; `-` is the default.

## Not yet

- The looks: the shell's bar entry, popout and lock screen card, "Send to phone" in Files and the launcher, the SMS window (decision 170, waiting on the mockup picks).
- MMS attachments (listed, not fetched), the phone's notifications (kdeconnectd posts them to the notification server itself), files received from the phone (`shareReceived`).
