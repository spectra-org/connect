# Connect service protocol (v1)

Line JSON over `$XDG_RUNTIME_DIR/spectra-connect.sock` (or `<SPECTRA_SOCKET>-connect`); every message an object with a `type`. Types: `crates/connect-core/src/protocol.rs`.

- The service sends `hello` (`version` 1, `pid`, `build`, `exe`: its real executable, so a client can tell another install or build, shell decision 108) and then `state` on connect. A client answers `hello` with `client` and `role`: `app` (the messages window), `cli` (the default) or `host` (Spectra's daemon, Files).
- `state` (`state`: `available`, `devices`) comes whole after `hello` and on every change. A device has `id`, `name`, `kind` (`phone`, `tablet`, `desktop`, `laptop`, `tv`, `unknown`), `reachable`, `paired`, `pairing` (`none`, `requested`: we asked, `incoming`: the phone asks), `battery` (`charge` 0-100, `charging`; absent when unknown), `network` (`kind` such as `LTE`, `strength` 0-4; absent without a cellular network), `commands` (`key`, `name`, `command`), `can` (`ping`, `ring`, `share`, `sms`, `commands`, `browse`: what works now, as kdeconnectd loads a device's plugins only while it is paired and in reach), `storage`, `unread` and `key`.
  - `storage` (absent while the SFTP plugin is not loaded): `mounted`, `mount_point` (kdeconnectd's, `$XDG_RUNTIME_DIR/<id>`, also while unmounted), `dirs` (`path`: absolute, under the mount point; `name`: the phone's name for it, e.g. `Internal storage`, `SD card`; empty until the first mount), `error` (why the last mount failed; absent otherwise).
  - `unread` (absent when 0): how many conversations have an unread newest message that the window has not shown (`seen`). A count only: every role sees it.
  - `key` (absent unless a pairing is in progress): kdeconnectd's verification key (`verificationKey`, 8 hex digits), which the phone shows too; any role sees it.
- Commands carry `seq` and `device` (an id, a name in any case, the start of either; empty: the config's `device`, else the one paired device in reach) and end in `done` (`seq`, `error` when refused or kdeconnectd failed): `ping` (`message`), `ring`, `share` (`url`: a link, or a `file://` URL for a file), `text`, `run` (`command`: key or name), `pair`, `accept`, `reject`, `unpair`. `done` without an error means kdeconnectd took it; KDE Connect does not tell whether the phone got it.
- Storage (any role): `mount` mounts the phone's storage (sshfs, by kdeconnectd) and answers `done` once it is mounted, or with the mount's `error` (kdeconnectd waits up to its own timeout); the `state` with `storage.mounted` comes before that `done`. `unmount` ends it. Both need `can.browse`.
- Received (any role): `received` (`device`, `url`, `path`) when the phone sent something through KDE Connect's share plugin: a file once it is complete (`url` `file://…`, `path` its local path), a text kdeconnectd wrote to a file (`path` only as `url`), or a link (`url`, no `path`).
- SMS (not for a host, which gets `done` with an error): `conversations` answers `conversations` (`conversations`: each conversation's newest message, newest first; `unread`: the thread ids that count as unread; `synced`: when the phone last sent messages, ms, 0 when not since the service started) and asks the phone for fresh ones; `messages` (`thread`, `skip`, `count`; 0: the config's `sms.messages`) answers `messages` with what the service saw so far and asks the phone for them; `send_sms` (`thread`, or `to`: numbers, and `text`); `seen` (`thread`): the window showed it, it no longer counts as unread until a newer message comes (kept in the state dir, `seen.json`); `contacts` answers `contacts` (`contacts`: `name`, `numbers`; from KDE Connect's synced vCards, empty without them). Messages kdeconnectd learns of come as `sms` (`device`, `message`) to the app and the CLI only. A message has `thread`, `uid`, `date` (ms), `body`, `addresses`, `kind` (`inbox`, `sent`, `draft`, `outbox`, `failed`, `queued`, `other`), `read`, `sub_id` and `attachments` (`part`, `mime`, `id`). Numbers are matched by their last nine digits.
- The window (any role may ask): `show` (`device`) sets the device the messages window shows; every `app` client gets `show` (`device`: its id) now, and each one that says `hello` later gets it at once.
- `quit` stops the service; every client gets `bye`.

## Examples

```
→ {"type":"mount","seq":3,"device":"Pixel"}
← {"type":"state","state":{"available":true,"devices":[{"id":"a1b2","name":"Pixel","kind":"phone","reachable":true,"paired":true,"pairing":"none","can":{"ping":true,"ring":true,"share":true,"sms":true,"commands":true,"browse":true},"storage":{"mounted":true,"mount_point":"/run/user/1000/a1b2","dirs":[{"path":"/run/user/1000/a1b2/storage/emulated/0","name":"Internal storage"}]},"unread":2}]}}
← {"type":"done","seq":3}
← {"type":"received","device":"a1b2","url":"file:///home/me/Downloads/IMG%201.jpg","path":"/home/me/Downloads/IMG 1.jpg"}
→ {"type":"seen","seq":4,"device":"a1b2","thread":7}
→ {"type":"show","seq":5,"device":"pix"}
← {"type":"show","device":"a1b2"}            (to app clients)
```
