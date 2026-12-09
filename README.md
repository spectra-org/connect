# Spectra Phone

Your phone on the desktop through [KDE Connect](https://kdeconnect.kde.org): its battery and network, ping and find my phone, files and links sent to it, its own commands, pairing and SMS. It is a client of the running `kdeconnectd` (over D-Bus), not a new KDE Connect: the phone keeps the official KDE Connect app, pairing and encryption stay in kdeconnectd. It works on its own or with the [Spectra shell](https://github.com/spectra-org/shell).

| What | Supported |
| --- | --- |
| Devices | name, kind, in reach, paired; pairing requests (accept, reject), pair, unpair |
| State | battery and charging, cellular network and strength |
| Actions | ping, find my phone, send files and links, text to the clipboard, the phone's commands |
| SMS | conversations, messages, send to a conversation or new numbers |

## Install

```nix
# flake.nix
inputs.spectra-phone.url = "github:spectra-org/phone";

# NixOS: kdeconnectd and its ports
programs.kdeconnect.enable = true;

# home-manager
imports = [ inputs.spectra-phone.homeManagerModules.default ];
programs.spectra.phone.enable = true;
```

Then `spectra-phone status`, `spectra-phone ping -`, `spectra-phone send - photo.jpg`.

Settings go under `programs.spectra.phone.settings` or in `~/.config/spectra/phone.toml` (`device`: the default device; `[sms] messages`). Everything it does, the CLI and how it works inside: `docs/details.md`; the socket protocol: `docs/protocol.md`.

## How it works now

- `spectra-phone serve` (the user unit `spectra-phone`) follows kdeconnectd on the session bus: every kdeconnectd signal reads the state again; SMS come as they arrive. It never starts kdeconnectd itself.
- Clients talk to it over `$XDG_RUNTIME_DIR/spectra-phone.sock` (line JSON, `docs/protocol.md`). The CLI starts it when none runs. Spectra's daemon connects as a `host`: devices and their state, never an SMS.
- No window yet: the SMS window and the shell's bar entry wait on the looks (shell decision 170).

## Licence

GPL-3.0-only (`LICENSE`). Shared code comes from the [kit](https://github.com/spectra-org/kit). The D-Bus names and signatures follow KDE Connect 26.08 (GPL-2.0-or-later); no KDE Connect code is in this repo.
