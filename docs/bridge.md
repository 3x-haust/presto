# Presto bridge: how the app, the browser extension and the CLI talk

The desktop app owns the bridge. While it runs it listens on a Unix socket at
`<data dir>/Presto/bridge.sock` (mode 0600; `PRESTO_HOME` moves the folder). The browser
extension reaches it through the native messaging host `presto-bridge`; the CLI connects
directly. Nothing else in Presto listens on the network.

## Framing

- Socket: one JSON object per line (UTF-8, `\n`).
- Browser ↔ `presto-bridge`: Chrome/Firefox native messaging (4-byte little-endian length,
  then JSON). `presto-bridge` forwards each message as one line and relays every line back.

Every request has `id` (number, chosen by the client) and `op`. Every reply has the same `id`
and `ok`. A failed reply has `error` (a sentence for people) and `code`:
`locked`, `denied`, `other-site`, `no-site`, `insecure`, `no-item`, `never`, `no-browser`,
`bad-request`, `busy`, `timeout`.

Events from the app carry `event` instead of `id`.

## First message: hello

```json
{"id":1,"op":"hello","client":"extension","browser":"chrome","version":"0.1.0"}
{"id":1,"op":"hello","client":"cli","agent":"Claude Code"}
```
Reply `{"id":1,"ok":true,"app":"0.1.0","locked":false}`. `agent` is absent for a person.

## Ops

| op | from | request | reply |
|---|---|---|---|
| `status` | any | | `locked`, `vaultId`, `items` |
| `show-unlock` | extension | | app brings its unlock window forward |
| `match` | extension | `url` | `items`: `[{id,title,type,username,totp,sites}]` for the page's site. No secret values. |
| `search` | extension | `query` | same shape, any site (for the popup search) |
| `fill` | extension | `item`, `url` | `fields`: `{label: value}` of the item, `totp`: current code or absent, `designations`: `{label: "username"\|"password"\|"card-number"\|...}`. Only after a person picked the item in the extension's own UI. Refused unless `fills_on(item, url) == ok`. |
| `generate` | extension | `url` | `password` (defaults: 20 chars, four sets) |
| `save` | extension | `url`, `title?`, `username`, `password` | the app asks the person "Save login?" / "Update password?"; reply `saved` (id) or `declined` |
| `agent-fill` | cli | `item`, `why?`, `url?` | `filled: true`, `url`, `title`. Values never come back. |
| `passkey-list` | extension | `origin`, `rpId`, `allow?` (credential ids) | `passkeys`: `[{item,title,credentialId,userName,displayName}]`. No keys. |
| `passkey-create` | extension | `origin`, `rpId`, `userHandle`, `userName`, `displayName`, `exclude?` | the app asks the person (`Host::ask_passkey`, Touch ID); reply `item`, `credentialId`, `attestationObject`, `authenticatorData`, `publicKey` (SPKI DER), `publicKeyAlgorithm` (-7), `transports`. Code `exists` when an excluded credential is in the vault. |
| `passkey-get` | extension | `origin`, `rpId`, `credentialId`, `clientDataHash` | the app asks the person; reply `credentialId`, `authenticatorData`, `signature` (DER), `userHandle` |
| `lock` | any | | locks every client |

All binary values are base64url without padding. For passkeys the extension builds
`clientDataJSON` itself (type, challenge, the page's origin, crossOrigin) and sends its
SHA-256. The app refuses any `rpId` that is not the page's host or a registrable parent of it
(never a public suffix), and plain http except localhost.

### agent-fill, step by step

1. The CLI (run by an agent) sends `agent-fill` with the item and a reason.
2. The app refuses `never` items, needs the vault unlocked for `unlocked` items, and lets
   `always` items through while locked only if the person allowed it on this device.
3. The app asks the person (Touch ID, or the app's approval window) with the agent's name,
   the item's title and the reason.
4. The app sends the event `{"event":"active-tab","request":R}` to connected extensions; each
   answers `{"id":..,"op":"active-tab","request":R,"url":"https://..."}` for its focused tab.
5. The app checks `fills_on(item, url)`. Only on `ok` does it send
   `{"event":"fill","request":R,"url":U,"fields":{...},"designations":{...},"totp":"123456"}`
   to that extension, which fills the tab only if its URL is still `U`, then answers
   `{"id":..,"op":"filled","request":R,"ok":true}`.
6. The app logs the activity (what, when, which agent, why) and replies `filled: true` to the CLI.

## Events

- `{"event":"locked"}`, `{"event":"unlocked"}`
- `active-tab`, `fill` (above)

## Native messaging host install

`presto install-browser` writes `com.presto.bridge.json` for Chrome, Chromium, Brave, Edge,
Arc, Vivaldi and Firefox, pointing at `presto-bridge` with only the Presto extension's id
allowed. `presto-bridge` refuses to start for any other caller origin.

## Who may connect

- The socket is mode 0600 in the app's folder, so only this user's programs reach it.
- The app reads the peer with `LOCAL_PEERPID` / `proc_pidpath` and only lets the bundled
  `presto-bridge` say `client: "extension"`.
- Release builds are compiled with `PRESTO_TEAM_ID`; the peer must then also pass
  `anchor apple generic and certificate leaf[subject.OU] = "<team>"`, checked on the peer's
  audit token (`LOCAL_PEERTOKEN`, so a reused pid cannot pass). Development builds skip this.
- `presto-bridge` only starts for the Presto extension's origin and when its parent is a known
  browser in /Applications.
- CLI clients (agents) can only ask for `agent-fill`, which needs the person's Touch ID each
  time and never returns values.
