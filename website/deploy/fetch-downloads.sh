#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Stage verified release assets on the same Alpine host as the static website.
set -eu

root=/var/www/upr-site
[ -d "$root" ] || { echo "Missing website directory: $root" >&2; exit 1; }
[ ! -e "$root/downloads" ] || { echo "Downloads already exist; no files changed." >&2; exit 1; }

stage=$(mktemp -d "$root/.downloads-stage.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
umask 022

while read -r digest product version file; do
    dir="$stage/$product/$version"
    mkdir -p "$dir"
    url="https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/$version/$file"
    echo "Fetching $product/$version/$file"
    curl -q --proto '=https' --proto-redir '=https' -fL --retry 2 "$url" -o "$dir/$file"
    (cd "$dir" && printf '%s  %s\n' "$digest" "$file" | sha256sum -c -)
    printf '%s  %s\n' "$digest" "$file" >> "$dir/SHA256SUMS"
done <<'FILES'
5da848a8217b9baba8b3ad40802fe01823f441c048efd48b3d7a622347287572 terminal v0.1.7 UPR-Terminal-Windows-x64-setup.exe
23d063aaa68d5a231f2ed703f6212b6aad15d21e9e798787b5d9cda47743652c terminal v0.1.7 upr-terminal-linux-amd64.deb
21f87f22eb9de50107c7131e6873c6ec8411b3febe597cce9802d328b6909abc terminal v0.1.7 UPR-Terminal-macOS-arm64.dmg
dcd71f18ff48843e11b88e384359a60948f1f791e770dbfe9d7b4563bcbda567 terminal v0.1.7 terminal-source.tar.gz
967f4301d49d1ebd9477080e006a6c41aef95a48a97305b0b54b8f4e2a71c973 station v0.1.8 upr-station-x86_64.tar.gz
afb6f8b2783e41c0bd7efd6a5db12d7bb5f840d7ca04ea454fed93b036454d9e station v0.1.8 upr-station-aarch64.tar.gz
74fa0d976b281674cf1954341ff0b2242ec7a3f6feb8b2d4aff53fb32e05d215 station v0.1.8 upr-station-armv7.tar.gz
FILES

chmod 755 "$stage"
mv "$stage" "$root/downloads"
trap - EXIT
echo "Verified downloads installed under $root/downloads"
