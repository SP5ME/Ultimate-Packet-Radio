# SPDX-License-Identifier: GPL-3.0-only
"""Verify UPR-owned files only. Review third-party licenses separately."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tomllib

SPDX = "GPL-3.0-only"
GPL_SHA256 = "3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986"
errors = []

if hashlib.sha256(Path("LICENSE").read_bytes().replace(b"\r\n", b"\n")).hexdigest() != GPL_SHA256:
    errors.append("LICENSE differs from the GNU GPL v3 text")
workspace = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["workspace"]
if workspace.get("package", {}).get("license") != SPDX:
    errors.append("Check workspace.package.license")
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
))
for package in metadata["packages"]:
    if package["license"] != SPDX or package["license_file"]:
        errors.append(package["manifest_path"])

# Current project directories contain only original code. Review scope before imports.
paths = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others",
                                 "--exclude-standard"]).decode().split("\0")
for name in filter(None, paths):
    path = Path(name)
    if path.suffix not in {".rs", ".cs", ".csproj", ".py", ".sh", ".ps1"} and path.name not in {
        "Cargo.toml", "rust-toolchain.toml"
    } and not name.startswith(".github/workflows/"):
        continue
    text = path.read_text(encoding="utf-8")
    prefix = "//" if path.suffix in {".rs", ".cs"} else "#"
    expected = f"{prefix} SPDX-License-Identifier: {SPDX}"
    if path.suffix == ".csproj":
        expected = f"<!-- SPDX-License-Identifier: {SPDX} -->"
    headers = [line for line in text.splitlines() if line.lstrip("/ #<!-").startswith("SPDX-License-Identifier:")]
    if headers != [expected]:
        errors.append(name)

if errors:
    sys.exit("\n".join(errors))
print(f"{SPDX} verification passed")
