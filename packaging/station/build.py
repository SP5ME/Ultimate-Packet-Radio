# SPDX-License-Identifier: GPL-3.0-only
# Copyright 2026 UltimatePR Station contributors. Adapted from package-server.py.
"""Build and smoke-test the exact static executable in the owner package."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from http.client import HTTPConnection

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
from package import notices, output, snapshot

TARGETS = {
    'x86_64': ('x86_64-unknown-linux-musl', 62, []),
    'aarch64': ('aarch64-unknown-linux-musl', 183, ['qemu-aarch64']),
    'armv7': ('armv7-unknown-linux-musleabihf', 40, ['qemu-arm']),
}


def digest(path):
    with path.open('rb') as binary:
        return hashlib.file_digest(binary, 'sha256').hexdigest()


def smoke(binary, runner, work):
    with subprocess.Popen([*runner, binary, '--bind', '127.0.0.1:19876',
                           '--config', 'station.conf', '--web-config', 'web.conf'],
                          cwd=work) as server:
        try:
            for _ in range(120):
                if server.poll() is not None:
                    sys.exit('Server exited before health check')
                client = HTTPConnection('127.0.0.1', 19876, timeout=2)
                try:
                    client.request('GET', '/healthz')
                    reply = client.getresponse()
                    if reply.status != 200 or reply.read().strip() != b'ok':
                        sys.exit('Invalid health check response')
                    if not (work / 'station.conf').is_file():
                        sys.exit('Missing persistent configuration')
                    account = work / 'operator.account'
                    if not account.is_file() or account.stat().st_mode & 0o077:
                        sys.exit('Missing or exposed operator account')
                    if (work / 'operator.initial').exists():
                        sys.exit('Unexpected generated initial password')
                    client.request('POST', '/api/auth/login', 'username=admin&password=packet', {
                        'Origin': 'http://127.0.0.1:19876',
                        'X-Station-Request': '1',
                        'Content-Type': 'application/x-www-form-urlencoded',
                    })
                    reply = client.getresponse()
                    if reply.status != 200 or json.load(reply).get('forceChange') is not False:
                        sys.exit('Default operator login failed or requires a password change')
                    return
                except (ConnectionError, TimeoutError):
                    time.sleep(0.5)
                finally:
                    client.close()
            sys.exit('Health check timed out')
        finally:
            server.terminate()
            try:
                server.wait(timeout=30)
            except subprocess.TimeoutExpired:
                server.kill()
                sys.exit('Station shutdown timed out')


def build(arch, work):
    target, machine, runner = TARGETS[arch]
    stage = work / f'upr-station-{arch}'
    stage.mkdir()
    source = snapshot(stage)
    notices(source, stage / 'notices')
    for item in ('install.sh', 'upr-station.service', 'upr-station.initd', 'README.md'):
        shutil.copy2(source / 'packaging/station' / item, stage)
    cmd = ['cargo', 'zigbuild', '--locked', '--offline', '--release', '--target',
           target, '-p', 'upr-station']
    subprocess.run([*cmd, '--target-dir', work / 'target'], cwd=source, check=True)
    # Use the same offline vendor tree and musl target for the native BLE helper.
    manifest = 'scripts/ble/native/Cargo.toml'
    subprocess.run([*cmd[:-2], '--manifest-path', manifest, '--target-dir', work / 'target'],
                   cwd=source, check=True)
    subprocess.run([sys.executable, source / 'apps/desktop/notices.py', '--manifest', manifest,
                    '--target', target, '--output', stage / 'notices/ble'], cwd=source, check=True)
    shutil.copy2(work / 'target' / target / 'release/upr-ble', stage / 'upr-ble')
    binary = stage / 'upr-station'
    shutil.copy2(work / 'target' / target / 'release' / binary.name, binary)
    with binary.open('rb') as file:
        header = file.read(20)
    if header[:4] != b'\x7fELF' or int.from_bytes(header[18:20], 'little') != machine:
        sys.exit('ELF architecture mismatch')
    if 'INTERP' in output('readelf', '-l', binary) or 'NEEDED' in output('readelf', '-d', binary):
        sys.exit('Station is not statically linked')
    smoke(binary, runner, work)
    (stage / 'BUILD.txt').write_text(
        f"UPR Station 0.1.8\narchitecture={arch}\nGit {output('git', 'rev-parse', 'HEAD')}\n"
        f"{output('rustc', '-vV')}\nRebuild in source/: {' '.join(cmd)}\n", encoding='utf-8')
    (stage / 'SHA256SUMS').write_text(''.join(
        f'{digest(p)}  {p.name}\n' for p in sorted(stage.iterdir()) if p.is_file()),
        encoding='ascii')
    subprocess.run(['sha256sum', '-c', 'SHA256SUMS'], cwd=stage, check=True)
    dest = ROOT / 'target' / 'station-owner'
    dest.mkdir(parents=True, exist_ok=True)
    archive = dest / (stage.name + '.tar.gz')
    subprocess.run(['tar', '-czf', archive, stage.name], cwd=work, check=True)
    (dest / (archive.name + '.sha256')).write_text(
        f'{digest(archive)}  {archive.name}\n', encoding='ascii')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('arch', choices=TARGETS)
    args = parser.parse_args()
    subprocess.run(['git', 'diff', '--quiet', 'HEAD', '--'], check=True)
    with tempfile.TemporaryDirectory() as directory:
        build(args.arch, Path(directory))
