#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
export ASTRO_TELEMETRY_DISABLED=1
npm ci --include=dev
npm run build
