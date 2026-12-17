#!/bin/sh
# os-turn engine dispatcher: start/stop/restart/status of the configured engine.
# Engine selection lives in /usr/local/etc/os-turn/engine.conf (rendered from
# the model via templates/OPNsense/Turn/os-turn/engine.conf).
set -u

ENGINE_CONF=/usr/local/etc/os-turn/engine.conf
ENGINE="$(sed -n 's/^engine=//p' "$ENGINE_CONF" 2>/dev/null)"
[ -z "$ENGINE" ] && ENGINE=none

case "$ENGINE" in
    coturn)
        exec /usr/local/etc/rc.d/turnserver "${1:-status}"
        ;;
    rust)
        exec /usr/local/etc/rc.d/os_turn_rs "${1:-status}"
        ;;
    *)
        # Disabled or engine file missing.
        if [ "${1:-status}" = "status" ]; then
            echo "os-turn: disabled (engine=none)"
            exit 1
        fi
        echo "os-turn: engine is not configured/enabled (engine=none)" >&2
        exit 1
        ;;
esac
