#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Pull a verified static website bundle and release files without inbound access.
set -eu
umask 077

root=/var/www/upr-site
state=/var/lib/upr-website
channel=https://raw.githubusercontent.com/SP5ME/Ultimate-Packet-Radio/website-deploy
[ "$(id -u)" = 0 ] || { echo 'Run as root' >&2; exit 1; }
[ -d "$root" ] || { echo "Missing website directory: $root" >&2; exit 1; }
install -d -m 700 "$state"
mkdir "$state/lock" 2>/dev/null || { echo 'Another update is running (or a stale lock exists)' >&2; exit 1; }
work=$(mktemp -d "$state/work.XXXXXXXX")
trap 'rm -rf -- "$work" "$state/lock"' EXIT

curl -q --proto '=https' --proto-redir '=https' -fsSL --retry 2 "$channel/site-bundle.sha256" -o "$work/site-bundle.sha256"
[ "$(wc -l < "$work/site-bundle.sha256")" -eq 1 ] || { echo 'Invalid bundle checksum file' >&2; exit 1; }
read -r expected filename extra < "$work/site-bundle.sha256"
[ "$filename" = site-bundle.tar.gz ] && [ -z "$extra" ] && printf '%s\n' "$expected" | grep -Eq '^[0-9a-f]{64}$' || {
    echo 'Invalid bundle checksum file' >&2; exit 1;
}
[ "$(cat "$state/current.sha256" 2>/dev/null || :)" != "$expected" ] || exit 0

curl -q --proto '=https' --proto-redir '=https' -fsSL --retry 2 "$channel/site-bundle.tar.gz" -o "$work/site-bundle.tar.gz"
(cd "$work" && sha256sum -c site-bundle.sha256)
if tar -tzf "$work/site-bundle.tar.gz" | grep -Eq '(^/|(^|/)\.\.(/|$))'; then
    echo 'Unsafe bundle path' >&2
    exit 1
fi
install -d -m 700 "$work/unpacked"
tar -xzf "$work/site-bundle.tar.gz" -C "$work/unpacked"
[ -f "$work/unpacked/site/index.html" ] && [ -f "$work/unpacked/site/en/index.html" ] && [ -f "$work/unpacked/site/pl/index.html" ] && [ -f "$work/unpacked/manifest.txt" ] || {
    echo 'Incomplete website bundle' >&2; exit 1;
}

install -d -m 700 "$work/assets" "$work/manifests"
while read -r digest product version file; do
    [ -n "$digest" ] || continue
    printf '%s\n' "$digest" | grep -Eq '^[0-9a-f]{64}$' || { echo 'Invalid asset digest' >&2; exit 1; }
    printf '%s\n' "$version" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' || { echo 'Invalid version' >&2; exit 1; }
    case "$product:$file" in
        terminal:UPR-Terminal-Windows-x64-setup.exe|terminal:upr-terminal-linux-amd64.deb|terminal:UPR-Terminal-macOS-arm64.dmg|terminal:terminal-source.tar.gz|station:upr-station-x86_64.tar.gz|station:upr-station-aarch64.tar.gz|station:upr-station-armv7.tar.gz) ;;
        *) echo 'Unexpected release asset' >&2; exit 1 ;;
    esac
    manifest_dir="$work/manifests/$product/$version"
    install -d -m 700 "$manifest_dir"
    printf '%s  %s\n' "$digest" "$file" >> "$manifest_dir/SHA256SUMS"
    target="$root/downloads/$product/$version/$file"
    if [ -f "$target" ] && [ "$(sha256sum "$target" | cut -d ' ' -f 1)" = "$digest" ]; then
        continue
    fi
    asset_dir="$work/assets/$product/$version"
    install -d -m 700 "$asset_dir"
    echo "Downloading $product/$version/$file"
    curl -q --proto '=https' --proto-redir '=https' -fsSL --retry 2 \
        "https://github.com/SP5ME/Ultimate-Packet-Radio/releases/download/$version/$file" -o "$asset_dir/$file"
    [ "$(sha256sum "$asset_dir/$file" | cut -d ' ' -f 1)" = "$digest" ] || { echo "Checksum mismatch: $file" >&2; exit 1; }
done < "$work/unpacked/manifest.txt"

# Publish assets first so the new HTML never links to a missing file.
while read -r digest product version file; do
    [ -n "$digest" ] || continue
    asset="$work/assets/$product/$version/$file"
    [ -f "$asset" ] || continue
    install -d -m 755 "$root/downloads/$product/$version"
    install -m 644 "$asset" "$root/downloads/$product/$version/$file"
done < "$work/unpacked/manifest.txt"
for manifest in "$work"/manifests/*/*/SHA256SUMS; do
    [ -f "$manifest" ] || continue
    version_dir=${manifest%/SHA256SUMS}
    version=${version_dir##*/}
    product_dir=${version_dir%/*}
    product=${product_dir##*/}
    install -d -m 755 "$root/downloads/$product/$version"
    install -m 644 "$manifest" "$root/downloads/$product/$version/SHA256SUMS"
done

find "$work/unpacked/site" -type d -exec chmod 755 {} +
find "$work/unpacked/site" -type f -exec chmod 644 {} +
cp -a "$work/unpacked/site/." "$root/"
cmp "$work/unpacked/site/index.html" "$root/index.html"
cmp "$work/unpacked/site/en/index.html" "$root/en/index.html"
cmp "$work/unpacked/site/pl/index.html" "$root/pl/index.html"
printf '%s\n' "$expected" > "$state/current.sha256"
echo "Website and release files updated: $expected"
