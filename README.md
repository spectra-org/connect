# Spectra Connect

Your phone or another device on the desktop through [KDE Connect](https://kdeconnect.kde.org): its battery and network, ping and find my phone, files and links sent to it, its own commands, pairing and SMS. It is a client of the running `kdeconnectd` (over D-Bus), not a new KDE Connect: the phone keeps the official KDE Connect app, pairing and encryption stay in kdeconnectd. It works on its own or with the [Spectra shell](https://github.com/spectra-org/shell).

| What | Supported |
| --- | --- |
| Devices | name, kind, in reach, paired; pairing requests (accept, reject), pair, unpair |
| State | battery and charging, cellular network and strength |
| Actions | ping, find my phone, send files and links, text to the clipboard, the phone's commands |
| SMS | conversations, messages, send to a conversation or new numbers |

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

Then `spectra-connect status`, `spectra-connect ping -`, `spectra-connect send - photo.jpg`.

Settings go under `programs.spectra.connect.settings` or in `~/.config/spectra/connect.toml` (`device`: the default device; `[sms] messages`). Everything it does, the CLI and how it works inside: `docs/details.md`; the socket protocol: `docs/protocol.md`.

## How it works now

- `spectra-connect serve` (the user unit `spectra-connect`) follows kdeconnectd on the session bus: every kdeconnectd signal reads the state again; SMS come as they arrive. It never starts kdeconnectd itself.
- Clients talk to it over `$XDG_RUNTIME_DIR/spectra-connect.sock` (line JSON, `docs/protocol.md`). The CLI starts it when none runs. Spectra's daemon connects as a `host`: devices and their state, never an SMS.
- No window yet: the SMS window and the shell's bar entry wait on the looks (shell decision 170).

## Licence

GPL-3.0-only (`LICENSE`). Shared code comes from the [kit](https://github.com/spectra-org/kit). The D-Bus names and signatures follow KDE Connect 26.08 (GPL-2.0-or-later); no KDE Connect code is in this repo.
