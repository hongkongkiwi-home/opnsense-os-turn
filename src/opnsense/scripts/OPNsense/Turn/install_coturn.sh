#!/bin/sh
# Install the coturn engine (FreeBSD ports net/turnserver) on OPNsense.
# INVARIANT (house rule, mirrors os-rustdesk-server install_server.sh):
# NEVER permanently enable the FreeBSD pkg repo. Enable it for the single
# install command, then restore the original OPNsense-only configuration.
set -eu

FREEBSD_CONF=/usr/local/etc/pkg/repos/FreeBSD.conf
BACKUP=""
if [ -f "$FREEBSD_CONF" ]; then
    BACKUP="$(mktemp /tmp/freebsd.conf.XXXXXX)"
    cp "$FREEBSD_CONF" "$BACKUP"
fi

restore_repo() {
    if [ -n "$BACKUP" ]; then
        mv "$BACKUP" "$FREEBSD_CONF"
    else
        rm -f "$FREEBSD_CONF"
    fi
}
trap restore_repo EXIT INT TERM

# Temporarily enable the FreeBSD repo.
mkdir -p /usr/local/etc/pkg/repos
cat > "$FREEBSD_CONF" <<'EOF'
FreeBSD: {
    enabled: yes
}
EOF

pkg update >/dev/null 2>&1 || pkg update
pkg install -y turnserver

echo "==> coturn installed:"
/usr/local/etc/rc.d/turnserver forcestatus >/dev/null 2>&1 || true
pkg info -x turnserver || true
