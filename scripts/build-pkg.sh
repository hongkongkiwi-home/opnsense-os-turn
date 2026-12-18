#!/bin/sh
# Build a native FreeBSD/OPNsense .pkg archive (os-turn-<version>.pkg).
# Run on FreeBSD/OPNsense (uses `pkg create`), or stage the package tree on macOS/Linux.
# If dist/turn-rs exists (CI-built on FreeBSD), the native Rust engine is bundled.
set -eu

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DEFAULT_ABI="$(pkg config ABI 2>/dev/null || echo FreeBSD:15:amd64)"
ABI="${TURN_ABI:-${DEFAULT_ABI}}"
DEFAULT_VERSION="$(awk -F= '/^PLUGIN_VERSION/ {gsub(/[ \t]/, "", $2); print $2; exit}' "$REPO_ROOT/Makefile" 2>/dev/null || echo 0.2.0)"
VERSION="${TURN_PLUGIN_VERSION:-${DEFAULT_VERSION:-0.2.0}}"
STAGE="$REPO_ROOT/dist/pkg-stage"
OUT_DIR="$REPO_ROOT/dist"

rm -rf "$STAGE"
mkdir -p "$STAGE/usr/local" "$OUT_DIR"

cp -R "$REPO_ROOT/src/etc" "$REPO_ROOT/src/opnsense" "$STAGE/usr/local/"
chmod 0755 "$STAGE/usr/local/etc/rc.d/os_turn_rs" \
           "$STAGE/usr/local/opnsense/scripts/OPNsense/Turn/"* 2>/dev/null || true

if [ -f "$REPO_ROOT/dist/turn-rs" ]; then
    mkdir -p "$STAGE/usr/local/bin"
    install -m 0755 "$REPO_ROOT/dist/turn-rs" "$STAGE/usr/local/bin/turn-rs"
    echo "==> bundling native Rust engine (dist/turn-rs)"
fi

(cd "$STAGE" && find usr -type f | sed 's|^|/|' | sort) > "$STAGE/plist"

cat >"$STAGE/+MANIFEST" <<EOF
name: "os-turn"
version: "${VERSION}"
origin: "net/os-turn"
categories: ["net"]
licenses: ["BSD2CLAUSE"]
comment: "Authenticated STUN/TURN server for WebRTC signalling (coturn or native Rust engine)"
www: "https://github.com/hongkongkiwi-selfhosted/opnsense-os-turn"
maintainer: "andy@starship.nexus"
prefix: "/"
abi: "${ABI}"
desc: "OPNsense plugin providing an authenticated STUN/TURN relay for WebRTC signalling. Two swappable engines: coturn (net/turnserver, RFC-complete) and turn-rs (bundled native Rust server, UDP). Time-limited REST-style credentials or long-term credentials, relay port range, external IP, TLS certs; firewall rules documented in README."
scripts: {
  post-install: "if [ ! id -u turnserver >/dev/null 2>&1 ]; then pw groupadd turnserver -g 778 >/dev/null 2>&1 || true; pw useradd turnserver -u 778 -g turnserver -d /var/db/os-turn -s /usr/sbin/nologin >/dev/null 2>&1 || true; fi\nmkdir -p /var/db/os-turn /usr/local/etc/os-turn\nchown turnserver:turnserver /var/db/os-turn\nif [ -f /usr/local/etc/rc.d/configd ]; then /usr/local/etc/rc.d/configd restart; fi\nif [ -f /usr/local/opnsense/mvc/script/run_migrations.php ]; then /usr/local/opnsense/mvc/script/run_migrations.php OPNsense/Turn; fi\nif [ -x /usr/local/sbin/configctl ]; then /usr/local/sbin/configctl template reload OPNsense/Turn >/dev/null 2>&1 || true; /usr/local/sbin/configctl template reload OPNsense/Syslog >/dev/null 2>&1 || true; /usr/local/sbin/configctl syslog reload >/dev/null 2>&1 || true; fi\nif [ -f /usr/local/etc/rc.configure_plugins ]; then /usr/local/etc/rc.configure_plugins POST_INSTALL; fi"
  pre-deinstall: "[ -x /usr/local/etc/rc.d/os_turn_rs ] && /usr/local/etc/rc.d/os_turn_rs stop >/dev/null 2>&1 || true; [ -x /usr/local/etc/rc.d/turnserver ] && /usr/local/etc/rc.d/turnserver stop >/dev/null 2>&1 || true"
  post-deinstall: "if [ -f /usr/local/etc/rc.configure_plugins ]; then /usr/local/etc/rc.configure_plugins POST_DEINSTALL; fi"
}
EOF

if command -v pkg >/dev/null 2>&1 && [ "$(uname -s)" = "FreeBSD" ]; then
    pkg create -M "$STAGE/+MANIFEST" -r "$STAGE" -p "$STAGE/plist" -o "$OUT_DIR"
    ls -lh "$OUT_DIR/os-turn-${VERSION}.pkg"
else
    echo "==> Staged FreeBSD package manifest & plist in $STAGE (run on FreeBSD with 'pkg create' to emit .pkg)"
fi
