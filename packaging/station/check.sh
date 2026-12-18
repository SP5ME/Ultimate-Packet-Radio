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
printf '%s\n' '#!/bin/sh' 'while [ "$1" != -o ]; do shift; done' 'echo bad > "$2"' > "$sandbox/curl"
chmod +x "$sandbox/curl"
if PATH="$sandbox:$PATH" sh get.sh --check; then exit 1; fi
