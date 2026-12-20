#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Copyright 2026 UltimatePR Station contributors. Local test installs only.
set -eu
fail() { printf '%s\n' "$*" >&2; exit 1; }
architecture() {
    case "$1:$2" in
        x86_64:64|amd64:64) echo x86_64 ;;
        aarch64:64|arm64:64) echo aarch64 ;;
        armv7*:32|armv8*:32|armhf:32|aarch64:32|arm64:32) echo armv7 ;;
        *) fail "Unsupported machine or userland: $1/$2" ;;
    esac
}
if [ "${1:-}" = --architecture ]; then architecture "$2" "$3"; exit; fi
[ "$#" = 0 ] || fail "Usage: sh install.sh"
[ "$(id -u)" = 0 ] || fail "Installation requires root"
PATH=/usr/sbin:/usr/bin:/sbin:/bin
export PATH
cd -P "$(dirname "$0")"
umask 022
# Alpine minimal images may omit getconf. In that case consult apk.
if command -v getconf >/dev/null; then
    arch=$(architecture "$(uname -m)" "$(getconf LONG_BIT)")
else
    case "$(apk --print-arch)" in
        x86_64|aarch64|armv7) arch=$(apk --print-arch) ;;
        *) fail "Cannot identify a supported userland" ;;
    esac
fi
grep -qx "architecture=$arch" BUILD.txt || fail "Package does not match $arch"
sha256sum -c SHA256SUMS || fail "Invalid installation files"

# Do not overwrite another service, data, account or the previous product.
home=/var/lib/upr-station
app=/opt/upr-station
unit=/etc/systemd/system/upr-station.service
init=/etc/init.d/upr-station
for path in "$home" "$app" "$unit" "$init"; do
    if [ -e "$path" ] || [ -L "$path" ]; then fail "Already exists: $path"; fi
done
if id upr-station >/dev/null 2>&1; then fail "Account upr-station already exists"; fi
if [ -d /run/systemd/system ] && command -v systemctl >/dev/null; then
    if systemctl cat upr-station.service >/dev/null 2>&1; then fail "Existing service"; fi
    system=systemd
    groupadd --system upr-station
    useradd --system --no-create-home --gid upr-station --home-dir "$home" --shell /sbin/nologin upr-station
elif [ -f /etc/alpine-release ] && command -v rc-service >/dev/null; then
    system=openrc
    addgroup -S upr-station
    adduser -S -D -H -h "$home" -G upr-station -s /sbin/nologin upr-station
else
    fail "Requires systemd or Alpine OpenRC"
fi
mkdir -p /opt
mkdir -m 0755 "$app"
cp upr-station upr-ble BUILD.txt LICENSE "$app/"
chmod 0755 "$app/upr-station" "$app/upr-ble"
cp -R notices licenses "$app/"
mkdir -m 0700 "$home"
printf 'bind=0.0.0.0:8080\nauth_enabled=true\n' > "$home/web.conf"
chmod 0600 "$home/web.conf"
chown upr-station:upr-station "$home/web.conf" "$home"
if [ "$system" = systemd ]; then
    install -m 0644 upr-station.service "$unit"
    systemctl daemon-reload
    if [ "${UPR_DEFER_START:-0}" != 1 ]; then systemctl enable --now upr-station.service; fi
else
    install -m 0755 upr-station.initd "$init"
    if [ "${UPR_DEFER_START:-0}" != 1 ]; then
        rc-update add upr-station default
        rc-service upr-station start
    fi
fi
if [ "${UPR_DEFER_START:-0}" != 1 ]; then
    for address in $(hostname -I 2>/dev/null || true); do
        case "$address" in *:*) continue ;; esac
        printf 'Station panel: http://%s:8080\n' "$address"
    done
    echo "Open http://<station-LAN-IP>:8080 · admin / packet · change the password at first login"
fi
