# SPDX-License-Identifier: GPL-3.0-only
"""Build native test packages offline from the exact sources included in each one."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def output(*args, cwd=None):
    return subprocess.check_output(args, cwd=cwd).decode("utf-8").strip()


def snapshot(stage):
    source = stage / "source"
    source.mkdir()
    # Export only the Git index. Never copy .git, local settings or target.
    subprocess.run(["git", "checkout-index", "--all", f"--prefix={source.as_posix()}/"],
                   check=True)
    config = output("cargo", "vendor", "--locked", "--sync", "scripts/ble/native/Cargo.toml", "--versioned-dirs", "vendor", cwd=source)
    if config:
        (source / ".cargo").mkdir(exist_ok=True)
        with (source / ".cargo/config.toml").open("x", encoding="utf-8") as file:
            file.write(config + "\n")
    for item in ["LICENSE", "docs/MANUAL-TESTS.md", "docs/LICENSING.md"]:
        shutil.copy2(source / item, stage)
    if (source / "licenses").is_dir():
        shutil.copytree(source / "licenses", stage / "licenses")
    return source


def notices(source, dest):
    # Include the workspace graph, also packages for other targets in vendor.
    graph = json.loads(output("cargo", "metadata", "--frozen", "--format-version=1", cwd=source))
    lines = []
    for package in graph["packages"]:
        if not package["source"]:
            continue
        name = f'{package["name"]}-{package["version"]}'
        folder = Path(package["manifest_path"]).parent
        directory = dest / "cargo" / name
        directory.mkdir(parents=True)
        for file in folder.iterdir():
            if file.is_file() and file.name.lower().startswith(
                ("license", "licence", "notice", "copying", "copyright", "authors")
            ):
                shutil.copy2(file, directory)
        # rumqttc publishes its Apache-2.0 declaration but omits the text in 0.24.
        if name == "rumqttc-0.24.0" and package["license"] == "Apache-2.0":
            shutil.copy2(source / "licenses/Apache-2.0.txt", directory)
            (directory / "AUTHORS").write_text("\n".join(package["authors"]), encoding="utf-8")
        if not any(directory.iterdir()) or not package["license"]:
            sys.exit(f"Review missing license for {name}")
        lines.append(f'{name}\t{package["license"]}\t{package["source"]}')
    dest.mkdir(exist_ok=True)
    (dest / "workspace.tsv").write_text("\n".join(sorted(lines)) + "\n", encoding="utf-8")
    rust = Path(output("rustc", "--print", "sysroot")) / "share/doc/rust"
    shutil.copytree(rust / "licenses", dest / "rust/licenses")
    shutil.copy2(rust / "COPYRIGHT-library.html", dest / "rust")


def package(stage, source, product, commit, compiler):
    target = stage.parent / "target"
    subprocess.run(["cargo", "build", "--release", "--locked", "--offline",
                    "-p", product, "--target-dir", target], cwd=source, check=True)
    name = product + (".exe" if sys.platform == "win32" else "")
    binary = stage / name
    shutil.copy2(target / "release" / name, binary)
    (stage / "BUILD.txt").write_text(
        f"{product} test build, GPL-3.0-only, without warranty\nGit {commit}\n{compiler}\n"
        f"Rebuild from source/: cargo build --release --frozen -p {product}\n"
        "See MANUAL-TESTS.md before running. Keep source and notices with this binary.\n",
        encoding="utf-8",
    )
    out = Path("target/owner") / product
    out.mkdir(parents=True, exist_ok=True)
    kind = "zip" if sys.platform == "win32" else "gztar"
    archive = Path(shutil.make_archive(str(out / product), kind, stage))
    (out / "SHA256SUMS").write_text(
        f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n", encoding="ascii"
    )
    binary.unlink()


def main():
    subprocess.run(["git", "diff", "--quiet", "HEAD", "--"], check=True)
    commit = output("git", "rev-parse", "HEAD")
    compiler = output("rustc", "-vV")
    with tempfile.TemporaryDirectory() as work:
        stage = Path(work) / "bundle"
        stage.mkdir()
        source = snapshot(stage)
        notices(source, stage / "notices")
        if sys.platform == "linux":
            package(stage, source, "upr-station", commit, compiler)


if __name__ == "__main__":
    main()
