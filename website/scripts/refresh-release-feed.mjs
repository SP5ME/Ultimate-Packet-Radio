// SPDX-License-Identifier: GPL-3.0-only
// Refresh the static website and deploy manifest from published GitHub releases.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = 'SP5ME/Ultimate-Packet-Radio';
const required = {
  terminal: [
    'UPR-Terminal-Windows-x64-setup.exe',
    'upr-terminal-linux-amd64.deb',
    'UPR-Terminal-macOS-arm64.dmg',
    'terminal-source.tar.gz',
  ],
  station: [
    'upr-station-x86_64.tar.gz',
    'upr-station-aarch64.tar.gz',
    'upr-station-armv7.tar.gz',
  ],
};

const releases = [];
for (let page = 1; page <= 5; page++) {
  const output = execFileSync('gh', ['api', `repos/${repo}/releases?per_page=100&page=${page}`], {
    encoding: 'utf8', maxBuffer: 8 * 1024 * 1024,
  });
  const batch = JSON.parse(output);
  if (!Array.isArray(batch)) throw new Error('Invalid GitHub release list');
  releases.push(...batch);
  if (batch.length < 100) break;
}

const stable = releases
  .filter((release) => !release.draft && !release.prerelease && release.published_at && /^v\d+\.\d+\.\d+$/.test(release.tag_name))
  .sort((a, b) => Date.parse(b.published_at) - Date.parse(a.published_at) || b.id - a.id);

function versionOrder(a, b) {
  const left = a.tag_name.slice(1).split('.').map(Number);
  const right = b.tag_name.slice(1).split('.').map(Number);
  for (let index = 0; index < 3; index++) {
    if (left[index] !== right[index]) return right[index] - left[index];
  }
  return Date.parse(b.published_at) - Date.parse(a.published_at);
}

function verifiedAssets(release, files) {
  const assets = new Map(release.assets?.map((asset) => [asset.name, asset]) ?? []);
  const selected = files.map((name) => assets.get(name));
  if (selected.some((asset) => !asset || asset.state !== 'uploaded' || !/^sha256:[0-9a-f]{64}$/.test(asset.digest ?? ''))) return null;
  return selected;
}

const chosen = {};
for (const [product, files] of Object.entries(required)) {
  const match = [...stable].sort(versionOrder).find((release) => verifiedAssets(release, files));
  if (!match) throw new Error(`No complete stable ${product} release`);
  chosen[product] = {
    version: match.tag_name.slice(1),
    tag: match.tag_name,
    date: match.published_at.slice(0, 10),
  };
}

function summary(body, language) {
  const match = body?.match(new RegExp(`^Website-${language}:\\s*(.+)$`, 'mi'));
  return match?.[1]?.trim().slice(0, 400) || (language === 'PL'
    ? 'Opublikowano nowe wydanie. Szczegóły znajdują się w informacjach o wydaniu.'
    : 'A new release is available. See the release notes for details.');
}

const history = stable.slice(0, 8).flatMap((release) => {
  const products = Object.entries(required)
    .filter(([, files]) => verifiedAssets(release, files))
    .map(([product]) => product);
  if (products.length === 0) return [];
  return [{
    version: release.tag_name.slice(1),
    date: release.published_at.slice(0, 10),
    changes: [{ products, pl: summary(release.body, 'PL'), en: summary(release.body, 'EN') }],
  }];
});

const manifest = [];
for (const [product, files] of Object.entries(required)) {
  const release = stable.find((entry) => entry.tag_name === chosen[product].tag);
  const assets = verifiedAssets(release, files);
  for (const asset of assets) manifest.push(`${asset.digest.slice(7)} ${product} ${chosen[product].tag} ${asset.name}`);
}

writeFileSync(resolve(root, 'src/data/release-feed.json'), `${JSON.stringify({ terminal: chosen.terminal, station: chosen.station, history }, null, 2)}\n`);
writeFileSync(resolve(root, 'deploy/release-manifest.txt'), `${manifest.join('\n')}\n`);
console.log(`Website release feed: Terminal ${chosen.terminal.tag}, Station ${chosen.station.tag}, ${manifest.length} verified assets`);
