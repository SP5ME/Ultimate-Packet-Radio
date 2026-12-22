#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
[ "$#" -eq 1 ] || { echo 'Usage: package-deploy.sh OUTPUT_DIRECTORY' >&2; exit 1; }
mkdir -p "$1"
output=$(cd "$1" && pwd)
[ -f dist/index.html ] && [ -f dist/en/index.html ] && [ -f dist/pl/index.html ] && [ -s deploy/release-manifest.txt ] || {
    echo 'Build the website and refresh release metadata first' >&2; exit 1;
}
stage=$(mktemp -d "$output/.stage.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
mkdir "$stage/site"
cp -a dist/. "$stage/site/"
cp deploy/release-manifest.txt "$stage/manifest.txt"
cp deploy/update-alpine.sh "$stage/update-alpine.sh"
cp deploy/upr-website.cron "$stage/upr-website.cron"
cp deploy/nginx-alpine.conf "$stage/nginx-alpine.conf"
find "$stage/site" -type d -exec chmod 755 {} +
find "$stage/site" -type f -exec chmod 644 {} +
chmod 644 "$stage/manifest.txt" "$stage/update-alpine.sh" "$stage/upr-website.cron" "$stage/nginx-alpine.conf"
tar --sort=name --mtime='@0' --owner=0 --group=0 --numeric-owner \
    -C "$stage" -cf - site manifest.txt update-alpine.sh upr-website.cron nginx-alpine.conf | gzip -n > "$output/site-bundle.tar.gz"
(cd "$output" && sha256sum site-bundle.tar.gz > site-bundle.sha256)
echo "Bundle: $output/site-bundle.tar.gz"
