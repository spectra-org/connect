# Spectra Connect

Your phone on the Linux desktop, through [KDE Connect](https://kdeconnect.kde.org).

## Features

- Battery, network, ping and find my phone.
- Send files, links and text to the phone; run its commands.
- Read and send SMS, with your contacts' names.
- Browse the phone's storage, also from [Spectra Files](https://github.com/spectra-org/files).
- Pair, unpair and switch plugins per device, several devices at once.
- A client of the `kdeconnectd` you already run: the phone keeps the official KDE Connect app, pairing and encryption stay in kdeconnectd.

Works on its own or with the [Spectra shell](https://github.com/spectra-org/shell).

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

## Usage

```sh
spectra-connect status
spectra-connect send - photo.jpg   # "-" is the default device
spectra-connect app open
spectra-connect messages
```

## Configuration

Settings go in `programs.spectra.connect.settings` or `~/.config/spectra/connect.toml`. The CLI and how it works: [`docs/details.md`](docs/details.md), the socket protocol: [`docs/protocol.md`](docs/protocol.md).

## Development

```sh
nix develop -c cargo test --workspace
nix develop -c tools/gallery/render.sh <outdir> all   # the window off-screen
nix flake check
```

## License

GPL-3.0-only. Shared code comes from the [kit](https://github.com/spectra-org/kit). The D-Bus names follow KDE Connect 26.08 (GPL-2.0-or-later); no KDE Connect code is in this repo.
