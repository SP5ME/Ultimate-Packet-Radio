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
