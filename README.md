<div align="center">

# os-turn — authenticated STUN/TURN on OPNsense

**Authenticated STUN/TURN relay for WebRTC signalling, with swappable `coturn` and bundled Rust `turn-rs` engines behind one OPNsense UI.**

<p>
  <a href="https://github.com/hongkongkiwi-selfhosted/opnsense-os-turn/actions/workflows/release.yml"><img src="https://github.com/hongkongkiwi-selfhosted/opnsense-os-turn/actions/workflows/release.yml/badge.svg" alt="CI Status" /></a>
  <a href="https://github.com/hongkongkiwi-selfhosted/opnsense-os-turn/releases/latest"><img src="https://img.shields.io/github/v/release/hongkongkiwi-selfhosted/opnsense-os-turn?label=release" alt="Latest Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-BSD--2--Clause-blue.svg" alt="License: BSD-2-Clause" /></a>
  <img src="https://img.shields.io/badge/OPNsense-25.x%20%28FreeBSD%2014%29-D94F00.svg" alt="OPNsense 25.x (FreeBSD 14)" />
  <img src="https://img.shields.io/badge/FreeBSD-14%20amd64-AB2B28.svg" alt="FreeBSD 14 amd64" />
</p>

<p>
  <a href="#installation">Installation</a> ·
  <a href="#firewall-user-managed-plugin-never-edits-pf-rules">Firewall</a> ·
  <a href="#minting-credentials-signalling-service-side">Credentials</a> ·
  <a href="#repo-layout--building">Building</a> ·
  <a href="#status--roadmap">Status</a> ·
  <a href="#related-opnsense-plugins">Related</a>
</p>

</div>

---

OPNsense plugin providing an authenticated STUN/TURN relay for WebRTC
signalling, with two swappable engines behind one engine-agnostic UI. Part of
the [`hongkongkiwi-selfhosted`](https://github.com/hongkongkiwi-selfhosted) OPNsense plugin
collection.

| Engine | What | Scope |
| --- | --- | --- |
| `coturn` (default) | FreeBSD `net/turnserver` pkg (coturn 4.x) | RFC 5389/5766/6062/6156, UDP + TCP + TLS (`turns:`) |
| `turn-rs` | Bundled native Rust server ([webrtc-rs `turn` crate](https://crates.io/crates/turn)) | UDP + TURN-over-TCP + DTLS (`turns:`); requires a concrete **Bind IP**; no RFC 6062 TCP-peer relays yet |

Auth modes (both engines): **time-limited credentials** (TURN REST API style —
username = unix expiry, credential = `base64(HMAC-SHA1(shared secret, username))`,
minted by your signalling service) or **long-term credentials** (static user
list, RFC 5389).

## Installation

### Current install (1-line script from `main`)

Run as `root` on the OPNsense firewall to install the plugin files and the
default `coturn` engine (`net/turnserver`, installed via
[`install_coturn.sh`](src/opnsense/scripts/OPNsense/Turn/install_coturn.sh)
which temporarily enables the FreeBSD pkg repo for that single install and
restores OPNsense's repo config):

```sh
fetch -o - https://raw.githubusercontent.com/hongkongkiwi-selfhosted/opnsense-os-turn/main/scripts/install.sh | sh
```

### Unified `opnsense-packages` repository (once released)

`os-turn` is registered in
[hongkongkiwi-selfhosted/opnsense-packages](https://github.com/hongkongkiwi-selfhosted/opnsense-packages),
but **no `v*` `.pkg` release has been tagged yet** (`Makefile` is at `0.2.0`),
so it is not yet live in the `opnsense-packages` pkg catalog. Once a `v*`
release is published, bootstrap the repository and install via `pkg`:

```sh
fetch -o /tmp/bootstrap.sh https://github.com/hongkongkiwi-selfhosted/opnsense-packages/releases/latest/download/bootstrap.sh && sh /tmp/bootstrap.sh
pkg install os-turn
```

### Manual `.pkg` install (bundles `turn-rs`)

CI builds a native FreeBSD `FreeBSD:14:amd64` `.pkg` (`os-turn-pkg` artifact on
every push/PR in [`.github/workflows/release.yml`](.github/workflows/release.yml),
and attached to [Releases](https://github.com/hongkongkiwi-selfhosted/opnsense-os-turn/releases)
once a `v*` tag is pushed). The `.pkg` bundles `/usr/local/bin/turn-rs`:

```sh
pkg add os-turn-<version>.pkg
```

To use the default `coturn` engine after a `.pkg` install, install
`net/turnserver` once with the bundled helper:

```sh
sh /usr/local/opnsense/scripts/OPNsense/Turn/install_coturn.sh
```

After installing by any method, open **Services → STUN/TURN** in the OPNsense
web UI.

## Firewall (user-managed, plugin never edits pf rules)

- WAN allow `3478/udp` + `3478/tcp` (STUN/TURN)
- Optional `5349/tcp` (coturn TURN over TLS) or `5349/udp` (turn-rs TURN over DTLS) for `turns:`
- UDP relay range from the UI (default `49152–49200`) — keep it narrow
- When using `turn-rs`: set a concrete **Bind IP** in the UI (`relay_ip` cannot be empty/`0.0.0.0`) and block multicast relay targets in pf if needed (`no-multicast-peers` is enforced in `coturn` only)

## Minting credentials (signalling service side)

```python
import hmac, hashlib, base64, time
secret = b"<staticAuthSecret from the UI>"
username = str(int(time.time()) + 600)          # expiry, seconds
credential = base64.b64encode(hmac.new(secret, username.encode(), hashlib.sha1).digest()).decode()
# iceServers entry: urls=["turn:firewall:3478?transport=udp"], username, credential
```

## Repo layout & building

```
Makefile                  plugin metadata (PLUGIN_NAME=turn -> os-turn pkg, v0.2.0)
pkg-descr                 FreeBSD port/package description
src/                      OPNsense plugin tree (model, controllers, views, templates, rc.d, scripts, dashboard widget)
engine/turn-rs/           native Rust engine (cargo test; vendor.sh for ports/CARGO_CRATES)
scripts/build-pkg.sh      native FreeBSD .pkg builder (CI: vmactions/freebsd-vm on FreeBSD 14.2)
scripts/install.sh        1-line installer (plugin + coturn)
scripts/deploy.sh         SSH sync helper for development (./scripts/deploy.sh [root@<fw-ip>])
.github/workflows/        PHP/shell/XML/JSON/Rust tests + FreeBSD .pkg build + tagged release & catalog dispatch
bench/                    engine benchmarking methodology (bench/README.md)
NOTES.md                  bring-up checklist and phase acceptance notes
```

Building via the `opnsense/plugins` ports framework expects `../../Mk/plugins.mk`;
day-to-day distribution is the self-built `.pkg` via [`scripts/build-pkg.sh`](scripts/build-pkg.sh)
(or [`scripts/deploy.sh`](scripts/deploy.sh) for SSH dev sync). To run the Rust
engine unit tests locally:

```sh
cd engine/turn-rs && cargo test
```

## Status / roadmap

Current source version: `0.2.0` (no `v*` release tag yet).

- [x] Phase 1: plugin scaffold, coturn template, configd actions, service widget
- [x] Phase 2: engine switch (model + templates + dispatcher), Rust engine (auth incl. TURN-REST credentials + unit tests), rc.d, CI pkg build
- [x] OPNsense integration: ACL/menu, Services widget, dashboard widget, syslog section, `+TARGETS` template mapping
- [ ] Bring-up verification on hardware (see [NOTES.md](NOTES.md) checklist)
- [x] `turn-rs`: TURN-over-TCP + DTLS (`turns:`) implemented via `transport.rs` multiplexed adapter + `dtls` 0.17 bridge (unit-tested); remaining upstream limits: RFC 6062 (relaying *to* TCP peers), `no-multicast-peers`
- [x] Benchmark vs coturn ([bench/README.md](bench/README.md)) — methodology ready, run on hardware

## TrueNAS / Docker

Also packaged as a TrueNAS SCALE app in [`truenas-packages`](https://github.com/hongkongkiwi-selfhosted/truenas-packages/tree/main/apps/turn), using the upstream `coturn/coturn` image.

## Related OPNsense Plugins

- [`hongkongkiwi-selfhosted/opnsense-packages`](https://github.com/hongkongkiwi-selfhosted/opnsense-packages) — unified OPNsense `pkg` repository for this org's plugins
- [`hongkongkiwi-selfhosted`](https://github.com/hongkongkiwi-selfhosted) — organization home
- [`os-authmonkey`](https://github.com/hongkongkiwi-selfhosted/opnsense-os-authmonkey) — self-hosted identity provider and forward-auth SSO
- [`os-rustdesk-server`](https://github.com/hongkongkiwi-selfhosted/opnsense-os-rustdesk-server) — self-hosted RustDesk ID/rendezvous and relay server

## License

BSD-2-Clause — see [LICENSE](LICENSE).
