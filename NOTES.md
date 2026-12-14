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
3. **Template output root**: `configctl template reload OPNsense/Turn` renders
   `templates/OPNsense/Turn/*` relative to its target root — confirm
   `turnserver.conf` -> `/usr/local/etc/turnserver.conf`,
   `turn-rs.conf` -> `/usr/local/etc/turn-rs.conf`,
   `os-turn/engine.conf` -> `/usr/local/etc/os-turn/engine.conf`.
   Fix `setup.sh` paths if the mapping differs.
4. **turn crate API pin**: code written against `appr-tc/turn` examples
   (`ServerConfig`, `ConnConfig`, `RelayAddressGeneratorRange`, `AuthHandler`,
   `Net::new(None)`). First `cargo build` generates Cargo.lock (the pin); if
   the published crate drifted, compiler errors land in `engine/turn-rs/src/main.rs`
   and `auth.rs` only (deliberately isolated).
5. **STUN binding**: expected answered natively by the turn crate (the upstream
   example adds no binding code). Verify with `turnutils_stunclient`; if not,
   add a binding responder in main.rs.
6. **turn-rs gaps** (by design, keep coturn default until closed): no TCP
   allocations (RFC 6062), no DTLS/TLS (`turns:`), no `no-multicast-peers`
   enforcement (filter at firewall).
7. **FreeBSD repo invariant**: install_coturn.sh enables the FreeBSD repo for
   one command then restores — keep it that way (house rule).

## Phase 2 acceptance checklist

- [x] UDP STUN binding + UDP TURN allocations (engine crate)
- [x] Auth: long-term + HMAC-SHA1 time-limited (unit tests in engine/turn-rs/src/auth.rs)
- [x] engine switch end-to-end (model -> engine.conf marker -> service.sh dispatch)
- [x] rc.d unprivileged daemon (`daemon -u turnserver`), setup.sh perms
- [x] CI: tests + FreeBSD .pkg build + release on tags
- [ ] cargo build green on FreeBSD (crate pin resolution) — needs CI or a FreeBSD box
- [ ] bench per bench/README.md; decide default engine from data
- [ ] turn-rs TCP/DTLS follow-up
