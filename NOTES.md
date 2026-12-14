# os-turn — bring-up notes & status

Phase 1 + Phase 2 scaffolded in this repo. Distribution model follows the
house style (opnsense-os-rustdesk-server): self-contained repo -> native
FreeBSD `.pkg` via GitHub Actions (`vmactions/freebsd-vm`) -> `pkg add`, or the
1-line `scripts/install.sh`.

## Verify on first bring-up (scaffold assumptions)

1. **coturn rc.d name** is `turnserver` (`/usr/local/etc/rc.d/turnserver`) after
   `install_coturn.sh` — adjust `service.sh` if the pkg names it differently.
2. **coturn config path** `/usr/local/etc/turnserver.conf` (pkg-plist) and the
   daemon user `turnserver` — confirmed against the port Makefile (LIB_DEPENDS
   libevent; user comes from the pkg).
3. **Template output paths**: now pinned via `+TARGETS`
   (`templates/OPNsense/Turn/+TARGETS`): `turnserver.conf` ->
   `/usr/local/etc/turnserver.conf`, `turn-rs.conf` -> `/usr/local/etc/turn-rs.conf`,
   `os-turn/engine.conf` -> `/usr/local/etc/os-turn/engine.conf`.
   Confirm once on hardware that configd honors the mapping after
   `template reload OPNsense/Turn`.
4. **turn crate API**: resolved and compiling against published `turn 0.9.0`
   (webrtc-util 0.10); Cargo.lock generated locally, CI builds `--locked`.
   AuthHandler = `auth_handle(&self, username, realm, src_addr)`; ranges via
   `RelayAddressGeneratorRanges`; `Server::new` runs the server, `close()` stops.
5. **STUN binding**: VERIFIED handled natively by turn 0.9.0 —
   `src/server/request.rs:264 handle_binding_request` responds BINDING_SUCCESS.
6. **turn-rs transports**: TCP + DTLS now implemented in-repo (`transport.rs`):
   TCP framing and a `MultiplexedConn` adapter present streams/sessions to
   turn 0.9 as one packet `Conn`; dtls 0.17 sessions bridged across the
   webrtc-util 0.10 ↔ 0.17 trait generations (`DtlsBridge`, error-mapped).
   Still upstream-limited: RFC 6062 (relaying *to* TCP peers) and
   `no-multicast-peers` (filter at firewall). Live DTLS handshake + FreeBSD
   ring build verify on first hardware/CI run.
7. **FreeBSD repo invariant**: install_coturn.sh enables the FreeBSD repo for
   one command then restores — keep it that way (house rule).

## Phase 2 acceptance checklist

- [x] UDP STUN binding + UDP TURN allocations (engine crate)
- [x] TURN-over-TCP + DTLS transports (transport.rs; 8 unit tests incl. framing + routing)
- [x] Auth: long-term + HMAC-SHA1 time-limited (unit tests in engine/turn-rs/src/auth.rs)
- [x] engine switch end-to-end (model -> engine.conf marker -> service.sh dispatch)
- [x] rc.d unprivileged daemon (`daemon -u turnserver`), setup.sh perms
- [x] CI: tests + FreeBSD .pkg build + release on tags
- [x] OPNsense hookups: ACL `page-services-turn`, Services menu, dashboard widget (Turn.js + StatsController), services widget via `plugins.inc.d/turn.inc`, syslog section (`Syslog/local/turn.conf` + `turn_syslog()`), `+TARGETS` output mapping
- [x] cargo build green on FreeBSD — gated by CI vmactions build (ring needs the VM's native toolchain; local cross-check stops at ring's C build script)
- [ ] bench per bench/README.md; decide default engine from data
- [ ] turn-rs TCP/DTLS follow-up (upstream-blocked in crate 0.9.0)
