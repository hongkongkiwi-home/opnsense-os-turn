# os-turn — authenticated STUN/TURN on OPNsense

OPNsense plugin providing an authenticated STUN/TURN relay for WebRTC
signalling, with two swappable engines behind one engine-agnostic UI:

| Engine | What | Scope |
| --- | --- | --- |
| `coturn` (default) | FreeBSD `net/turnserver` pkg (coturn 4.x) | RFC 5389/5766/6062/6156, UDP + TCP + TLS (`turns:`) |
| `turn-rs` | Bundled native Rust server ([webrtc-rs `turn` crate](https://github.com/appr-tc/turn)) | UDP + TURN-over-TCP + DTLS (`turns:`); no RFC 6062 TCP-peer relays yet |

Auth modes (both engines): **time-limited credentials** (TURN REST API style —
username = unix expiry, credential = base64(HMAC-SHA1(shared secret, username)),
minted by your signalling service) or **long-term credentials** (static user
list, RFC 5389).

## Install

```sh
# 1-liner on the firewall (installs plugin + coturn engine)
fetch -o - https://raw.githubusercontent.com/hongkongkiwi-home/opnsense-os-turn/main/scripts/install.sh | sh
```

Or download `os-turn-<version>.pkg` from
[Releases](https://github.com/hongkongkiwi-home/opnsense-os-turn/releases)
(bundles the turn-rs binary; coturn gets installed on first engine start) and
`pkg add os-turn-<version>.pkg`.

Then: **Services → STUN/TURN**.

## Firewall (user-managed, plugin never edits pf rules)

- WAN allow `3478/udp + /tcp` (STUN/TURN)
- Optional `5349/tcp` (TURN over TLS)
- UDP relay range from the UI (default `49152–49200`) — keep it narrow

## Minting credentials (signalling service side)

```python
import hmac, hashlib, base64, time
secret = b"<staticAuthSecret from the UI>"
username = str(int(time.time()) + 600)          # expiry, seconds
credential = base64.b64encode(hmac.new(secret, username.encode(), hashlib.sha1).digest()).decode()
# iceServers entry: urls=["turn:firewall:3478?transport=udp"], username, credential
```

## Repo layout

```
Makefile                  plugin metadata (PLUGIN_NAME=turn -> os-turn pkg)
src/                      OPNsense plugin tree (model, controllers, templates, rc.d, scripts)
engine/turn-rs/           native Rust engine (cargo test; vendor.sh for ports/CARGO_CRATES)
scripts/build-pkg.sh      native FreeBSD .pkg (CI: vmactions/freebsd-vm)
scripts/install.sh        1-line installer
.github/workflows/        test + build + release on tags
bench/                    engine benchmarking methodology
```

Building the plugin repo standalone expects the `opnsense/plugins` framework
(`Mk/plugins.mk`) for the ports route; day-to-day distribution is the
self-built `.pkg`.

## Status / roadmap

- [x] Phase 1: plugin scaffold, coturn template, configd actions, service widget
- [x] Phase 2: engine switch (model + templates + dispatcher), Rust engine (auth incl. TURN-REST credentials + unit tests), rc.d, CI pkg build
- [x] OPNsense integration: ACL/menu, Services widget, dashboard widget, syslog section, `+TARGETS` template mapping
- [ ] Bring-up verification on hardware (see NOTES.md checklist)
- [x] turn-rs: TURN-over-TCP + DTLS (`turns:`) implemented via transport.rs multiplexed adapter + dtls 0.17 bridge (unit-tested); remaining upstream limit: RFC 6062 (relaying *to* TCP peers), `no-multicast-peers`
- [x] Benchmark vs coturn (bench/README.md) — methodology ready, run on hardware
