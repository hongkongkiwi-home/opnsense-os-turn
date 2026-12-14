# AGENTS.md — OPNsense STUN/TURN (`os-turn`)

## Architecture
- **OPNsense MVC Plugin (`src/opnsense/mvc/`):** PHP 8 + Volt + XML model under `OPNsense\Turn`, RBAC ACL `page-services-turn`. The model is **engine-agnostic** (engine, enabled, ports, bind/external IP, relay range, auth mode, realm, users, TLS).
- **Dashboard widget:** `src/opnsense/www/js/widgets/Turn.js` + `Metadata/Turn.xml`, fed by `Api/StatsController.php` (`/api/turn/service/stats`) — status pill, engine, ports, relay range, realm.
- **Services + syslog sections:** `src/etc/inc/plugins.inc.d/turn.inc` registers the service (per engine) and the `turn` syslog facility; `templates/OPNsense/Syslog/local/turn.conf` matches `turnserver` and `os_turn_rs` programs.
- **Engine selection:** templates render `engine.conf` marker to `/usr/local/etc/os-turn/engine.conf`; `scripts/service.sh` dispatches start/stop/restart/status to the matching rc.d script. Both engine configs are rendered on every save (`setup.sh`).
- **Engines:**
  - `coturn` (default): FreeBSD `net/turnserver` pkg, RFC 5389/5766/6062/6156, TCP + TLS. Installed by `scripts/install.sh` -> `install_coturn.sh`.
  - `turn-rs`: native Rust server (`engine/turn-rs`, webrtc-rs `turn` crate + dtls crate), UDP + TURN-over-TCP + DTLS (`turns:`). Bundled as `/usr/local/bin/turn-rs` in release .pkg builds. Cannot relay *to* TCP peers (RFC 6062).
- **Auth:** `secret` mode = TURN REST API style time-limited credentials (username = unix expiry, credential = base64(HMAC-SHA1(secret, username))); minted by your signalling service, verified here. `longterm` = static user list.

## Commands
```sh
# PHP syntax checks
find src -name '*.php' -print0 | xargs -0 -n1 php -l
# Shell syntax checks
sh -n scripts/*.sh src/opnsense/scripts/OPNsense/Turn/*.sh src/etc/rc.d/os_turn_rs
# Rust engine tests
cd engine/turn-rs && cargo test
# Build native FreeBSD .pkg (on FreeBSD/OPNsense; CI does the same in vmactions)
sh scripts/build-pkg.sh
# Deploy to OPNsense over SSH
sh scripts/deploy.sh root@<firewall>
```

## Non-Obvious Invariants
- **Never permanently enable the FreeBSD pkg repo:** `install_coturn.sh` enables it for one `pkg install turnserver`, then restores the original repo config.
- **Unprivileged execution:** both engines run as `turnserver` (uid 778). turn-rs additionally gets `-u`/`-g` via `daemon(8)`.
- **Engine-agnostic model:** never leak coturn or turn-rs config syntax into the MVC model; engine specifics live only in `src/opnsense/service/templates/OPNsense/Turn/`.
- **Narrow relay range:** default 49152-49200; never widen in templates. Firewall rules are user-managed (README documents them); the plugin never edits pf rules.
- **Secrets:** `staticAuthSecret` is written only into engine configs (chmod 640, owner turnserver) and never logged.
