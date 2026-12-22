# SPDX-License-Identifier: GPL-3.0-only
"""Reject desktop installers that would be mistaken for an older release."""

import json
import os
from pathlib import Path
import re
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parent
manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
lock = tomllib.loads((ROOT / "Cargo.lock").read_text())
tauri = json.loads((ROOT / "tauri.conf.json").read_text())
version = manifest["package"]["version"]
locked = next(package["version"] for package in lock["package"] if package["name"] == manifest["package"]["name"])
if version != locked or version != tauri["version"]:
    raise SystemExit(f"Desktop version mismatch: Cargo={version}, lock={locked}, Tauri={tauri['version']}")

repo = os.environ.get("GITHUB_REPOSITORY", "SP5ME/Ultimate-Packet-Radio")
releases = json.loads(subprocess.check_output(
    ["gh", "api", f"repos/{repo}/releases?per_page=100"], text=True,
))
published = []
for release in releases:
    tag = release.get("tag_name", "")
    if release.get("draft") or release.get("prerelease") or not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        continue
    if any(asset.get("name") == "UPR-Terminal-Windows-x64-setup.exe" for asset in release.get("assets", [])):
        published.append(tuple(map(int, tag[1:].split("."))))
if not published:
    raise SystemExit("No published Terminal installer found to compare against")
current = tuple(map(int, version.split(".")))
latest = max(published)
if current <= latest:
    raise SystemExit(f"Desktop installer {version} must be newer than published Terminal {'.'.join(map(str, latest))}")
print(f"Desktop installer {version} is newer than published Terminal {'.'.join(map(str, latest))}")
