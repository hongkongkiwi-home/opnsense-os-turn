#!/bin/sh

# os-turn: render engine configs + engine marker and fix permissions.
configctl template reload OPNsense/Turn

mkdir -p /usr/local/etc/os-turn
chmod 755 /usr/local/etc/os-turn
[ -f /usr/local/etc/os-turn/engine.conf ] && chmod 644 /usr/local/etc/os-turn/engine.conf

# coturn engine config (renders "disabled" stub when another engine is active)
CFG=/usr/local/etc/turnserver.conf
touch "${CFG}"
chown turnserver:turnserver "${CFG}"
chmod 640 "${CFG}"

# turn-rs engine config (readable by the unprivileged engine user)
RS=/usr/local/etc/turn-rs.conf
touch "${RS}"
chown turnserver:turnserver "${RS}"
chmod 640 "${RS}"

exit 0
