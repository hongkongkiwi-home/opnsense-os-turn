#!/bin/sh
# 1-line installer for os-turn on OPNsense (run as root):
#   fetch -o - https://raw.githubusercontent.com/hongkongkiwi-selfhosted/opnsense-os-turn/main/scripts/install.sh | sh
# Installs the plugin files and the coturn engine (net/turnserver).
set -eu

REPO_URL="${TURN_PLUGIN_REPO_URL:-https://github.com/hongkongkiwi-selfhosted/opnsense-os-turn}"
TMPDIR="$(mktemp -d /tmp/os-turn-install.XXXXXX)"
trap 'rm -rf "$TMPDIR"' EXIT

echo "==> Downloading opnsense-os-turn..."
fetch -o "$TMPDIR/src.tar.gz" "${REPO_URL}/archive/refs/heads/main.tar.gz"
tar -xzf "$TMPDIR/src.tar.gz" -C "$TMPDIR"
SRC_DIR="$(find "$TMPDIR" -maxdepth 1 -type d -name 'opnsense-os-turn-*' | head -n 1)"
if [ -z "$SRC_DIR" ]; then
    echo "ERROR: failed to extract source archive" >&2
    exit 1
fi

echo "==> Copying plugin files to /usr/local/..."
cp -R "$SRC_DIR/src/etc" "$SRC_DIR/src/opnsense" /usr/local/
chmod 0755 /usr/local/etc/rc.d/os_turn_rs \
           /usr/local/opnsense/scripts/OPNsense/Turn/*

# Unprivileged service user (also created by the coturn pkg).
if ! id -u turnserver >/dev/null 2>&1; then
    pw groupadd turnserver -g 778 >/dev/null 2>&1 || true
    pw useradd turnserver -u 778 -g turnserver -d /var/db/os-turn -s /usr/sbin/nologin || true
fi
mkdir -p /var/db/os-turn /usr/local/etc/os-turn
chown turnserver:turnserver /var/db/os-turn

if [ ! -x /usr/local/etc/rc.d/turnserver ]; then
    echo "==> Installing coturn engine (FreeBSD net/turnserver)..."
    sh /usr/local/opnsense/scripts/OPNsense/Turn/install_coturn.sh
fi

if [ -f /usr/local/etc/rc.d/configd ]; then
    /usr/local/etc/rc.d/configd restart
fi
if [ -f /usr/local/opnsense/mvc/script/run_migrations.php ]; then
    /usr/local/opnsense/mvc/script/run_migrations.php OPNsense/Turn
fi
if [ -x /usr/local/sbin/configctl ]; then
    /usr/local/sbin/configctl template reload OPNsense/Turn >/dev/null 2>&1 || true
    /usr/local/sbin/configctl template reload OPNsense/Syslog >/dev/null 2>&1 || true
    /usr/local/sbin/configctl syslog reload >/dev/null 2>&1 || true
fi
if [ -f /usr/local/etc/rc.configure_plugins ]; then
    /usr/local/etc/rc.configure_plugins POST_INSTALL
fi

echo "==> os-turn installed! Open OPNsense GUI -> Services -> STUN/TURN"
echo "    (native Rust engine: install a release .pkg from $REPO_URL/releases"
echo "     which bundles /usr/local/bin/turn-rs, then pick engine 'turn-rs' in the UI)"
