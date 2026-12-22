#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Public bootstrap for the latest published Station package. Keep main last for curl | sh.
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

# GitHub's /latest excludes previews and can point at a Terminal-only build.
latest_station() {
    command -v jq >/dev/null || fail "Install jq first (Debian: sudo apt install jq)"
    repo=SP5ME/Ultimate-Packet-Radio
    # Hosted runners share unauthenticated API limits. Never pass this
    # header to package downloads or follow redirects on the API call.
    set --
    if [ -n "${UPR_API_HEADERS:-}" ]; then
        set -- -H "@$UPR_API_HEADERS"
    fi
    page=1
    while :; do
        curl -q --proto '=https' -fsS --retry 2 "$@" \
            "https://api.github.com/repos/$repo/releases?per_page=100&page=$page" \
            -o "$work/page-$page.json"
        count=$(jq -e 'if type=="array" then length else error("Invalid release list") end' "$work/page-$page.json")
        [ "$count" -eq 100 ] || break
        page=$((page+1))
    done
    jq -es --arg name "upr-station-$arch.tar.gz" '
        [ .[][] | select(.draft == false and .prerelease == false and .published_at != null)
          | . as $release | .assets[] | select(.name == $name)
          | {date:$release.published_at, id:$release.id, tag:$release.tag_name, state, digest}
        ] | max_by([.date,.id])
        | if . == null then error("No stable Station package for " + $name)
          elif .state != "uploaded" or
               ((.digest // "") | test("^sha256:[0-9a-f]{64}$") | not) or
               (.tag | test("^[A-Za-z0-9][A-Za-z0-9._+-]*$") | not)
          then error("Invalid Station package metadata")
          else . end
    ' "$work"/page-*.json > "$work/selected"
    tag=$(jq -er .tag "$work/selected")
    sha=$(jq -er '.digest[7:]' "$work/selected")
    base="https://github.com/$repo/releases/download/$tag"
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
        x86_64|armv7|aarch64) ;;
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

    work=$(mktemp -d)
    trap 'rm -rf -- "$work"' EXIT
    latest_station
    echo "UPR Station · $arch · $tag"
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
    UPR_DEFER_START=1 sh install.sh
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
            if admin grep -qx 'bind=0.0.0.0:8080' /var/lib/upr-station/web.conf; then
                for address in $(hostname -I 2>/dev/null || true); do
                    case "$address" in *:*) continue ;; esac
                    printf 'Station panel: http://%s:8080\n' "$address"
                done
                echo "Open http://<station-LAN-IP>:8080 · admin / packet · change the password at first login"
            else
                echo "http://127.0.0.1:8080"
                if admin test -f /var/lib/upr-station/operator.initial; then
                    echo "Initial password in /var/lib/upr-station/operator.initial."
                else
                    echo "Default login: admin / packet."
                fi
            fi
            return
        fi
        sleep 1
    done
    fail "Installed but /healthz unavailable. Check upr-station service logs."
}

main "$@"
