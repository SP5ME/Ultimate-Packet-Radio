#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Public bootstrap for the pinned Station preview. Keep main last for curl | sh.
set -eu

fail() { echo "UPR: $*" >&2; exit 1; }

detect() {
    case "$1:$2" in
        x86_64:64) arch=x86_64 ;;
        aarch64:64|arm64:64) arch=aarch64 ;;
        armv7*:32|armv8*:32|aarch64:32|arm64:32) arch=armv7 ;;
        *) fail "Unsupported CPU or userspace: $1/$2" ;;
    esac
}

admin() {
    if [ "$(id -u)" = 0 ]; then "$@"
    elif command -v sudo >/dev/null; then sudo "$@"
    else doas "$@"
    fi
}

main() {
    mode=${1:---install}
    case "$mode" in
        --architecture) detect "$2" "$3"; echo "$arch"; return ;;
        --install|--check|--update|--uninstall) ;;
        *) fail "Use --install, --check, --update or --uninstall" ;;
    esac
    [ "$#" -le 1 ] || fail "Unexpected arguments"
    [ "$(uname -s)" = Linux ] || fail "Linux required"
    if command -v getconf >/dev/null; then
        detect "$(uname -m)" "$(getconf LONG_BIT)"
    else
        arch=$(apk --print-arch)
    fi
    case "$arch" in
        x86_64) sha=9031e74487ff7cd2730da922644fad726edd3390fac1cea87aae186a0ebf0365 ;;
        aarch64) sha=95bf0b901c62d5ab8f521c1bdb5eac5ee40cd9de505db7d406a33ccbd8c6721e ;;
        armv7) sha=7987ed0576c46af9213d9c7bb7be79ab1a751ac0388a873a6e31246e3f09ed33 ;;
        *) fail "Unsupported CPU" ;;
    esac
    app=/opt/upr-station
    if [ "$mode" != --check ]; then
        if [ -d /run/systemd/system ]; then init=systemd
        elif [ -f /etc/alpine-release ] && command -v rc-service >/dev/null; then init=openrc
        else fail "Requires systemd or Alpine OpenRC"
        fi
        case "$mode" in
            --install)
                [ ! -e "$app" ] || fail "Already installed. No files changed."
                ;;
            --update|--uninstall)
                [ -f "$app/.upr-managed" ] && [ ! -L "$app" ] || fail "Not managed by this installer"
                if [ "$mode" = --uninstall ]; then
                    if [ "$init" = systemd ]; then
                        admin systemctl disable --now upr-station.service
                        admin rm -f /etc/systemd/system/upr-station.service
                        admin systemctl daemon-reload
                    else
                        admin rc-service upr-station stop
                        admin rc-update del upr-station default
                        admin rm -f /etc/init.d/upr-station
                    fi
                    admin rm -rf /opt/upr-station
                    echo "Removed program and service. Kept account and /var/lib/upr-station."
                    return
                fi
                ;;
        esac
    fi

    base=https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/v0.1.5-dev.1
    work=$(mktemp -d)
    trap 'rm -rf -- "$work"' EXIT
    echo "UPR Station · $arch · v0.1.5-dev.1"
    curl -q --proto '=https' -fsSL --retry 2 "$base/upr-station-$arch.tar.gz" -o "$work/package"
    echo "$sha  $work/package" | sha256sum -c -
    [ "$mode" != --check ] || return 0

    # Recheck a private copy before executing package code with privileges.
    admin sh -s -- "$work/package" "$sha" "$arch" "$mode" <<'ROOT'
set -eu
stage=$(mktemp -d /tmp/upr.XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
cd "$stage"
cp "$1" package
echo "$2  package" | sha256sum -c -
dir=upr-station-$3
tar -xzf package "$dir/install.sh" "$dir/upr-station" "$dir/upr-ble" "$dir/BUILD.txt" \
    "$dir/LICENSE" "$dir/LICENSING.md" "$dir/MANUAL-TESTS.md" "$dir/notices" "$dir/licenses" "$dir/SHA256SUMS" "$dir/README.md" \
    "$dir/upr-station.service" "$dir/upr-station.initd"
cd "$dir"
app=/opt/upr-station
if [ "$4" = --install ]; then
    sh install.sh
else
    sha256sum -c SHA256SUMS
    grep -qx "architecture=$3" BUILD.txt
    [ -f "$app/.upr-managed" ] && [ ! -L "$app" ] || exit 1
    if cmp -s BUILD.txt "$app/BUILD.txt" && cmp -s upr-station "$app/upr-station" && cmp -s upr-ble "$app/upr-ble"; then
        echo "Station already matches this build."
        exit 0
    fi
    # Keep the service definition, account, permissions and operator data.
    next=$(mktemp -d /opt/upr-next.XXXXXXXX)
    chmod 755 "$next"
    cp -R notices licenses LICENSE BUILD.txt upr-station upr-ble "$next/"
    chmod 755 "$next/upr-station" "$next/upr-ble"
    touch "$next/.upr-managed"
    old="$next.previous"
    mv "$app" "$old"
    mv "$next" "$app" || { mv "$old" "$app"; exit 1; }
    echo "Previous binaries: $old"
fi
touch "$app/.upr-managed"
ROOT
    if [ "$mode" = --update ]; then
        echo "Restart upr-station when ready to apply the verified binaries."
        return
    fi
    if [ "$init" = systemd ]; then
        admin systemctl enable --now upr-station.service
    else
        admin rc-update add upr-station default
        admin rc-service upr-station start
    fi
    for attempt in 1 2 3 4 5 6 7 8 9 10; do
        if curl -q --noproxy '*' -fs --max-time 2 http://127.0.0.1:8080/healthz >/dev/null; then
            echo "http://127.0.0.1:8080 · admin · initial password in /var/lib/upr-station/operator.initial"
            return
        fi
        sleep 1
    done
    fail "Installed but /healthz unavailable. Check upr-station service logs."
}

main "$@"
