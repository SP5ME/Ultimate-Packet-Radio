#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
set -eu
cd "$(dirname "$0")"
sh -n install.sh
sh -n upr-station.initd
[ "$(sh install.sh --architecture x86_64 64)" = x86_64 ]
[ "$(sh install.sh --architecture aarch64 64)" = aarch64 ]
[ "$(sh install.sh --architecture aarch64 32)" = armv7 ]
[ "$(sh install.sh --architecture armv7l 32)" = armv7 ]
if sh install.sh --architecture armv6l 32; then exit 1; fi
if sh install.sh --architecture i686 32; then exit 1; fi
sh -n get.sh
for pair in 'aarch64 32' 'aarch64 64' 'x86_64 64' 'armv7l 32'; do
    set -- $pair
    [ "$(sh get.sh --architecture "$1" "$2")" = "$(sh install.sh --architecture "$1" "$2")" ]
done
if sh get.sh --architecture armv6l 32; then exit 1; fi
if sh get.sh --architecture i686 32; then exit 1; fi
# A broken download must fail before any privileged operation.
sandbox=$(mktemp -d)
trap 'rm -rf "$sandbox"' EXIT
cat > "$sandbox/curl" <<'MOCK'
#!/bin/sh
set -eu
while [ "$1" != -o ]; do url=$1; shift; done
case "$url" in
    *'/releases?per_page=100&page=1')
        name=upr-station-$(sh get.sh --architecture "$(uname -m)" "$(getconf LONG_BIT)").tar.gz
        hash=$(printf package | sha256sum | cut -d' ' -f1)
        jq -n --arg name "$name" --arg digest "sha256:$hash" '
            def item($date;$tag;$file):
                {published_at:$date,tag_name:$tag,draft:false,
                 assets:[{name:$file,state:"uploaded",digest:$digest}]};
            [item("2026-03-01";"terminal";"installer.exe"),
             item("2026-02-01";"preview";$name) + {prerelease:true},
             item("2026-04-01";"draft";$name) + {draft:true},
             item("2026-01-01";"old";$name)]
        ' > "$2"
        ;;
    */download/preview/*) printf '%s' "$PAYLOAD" > "$2" ;;
    *) exit 1 ;;
esac
MOCK
chmod +x "$sandbox/curl"
export PATH="$sandbox:$PATH"
PAYLOAD=package sh get.sh --check
if PAYLOAD=bad sh get.sh --check; then exit 1; fi
