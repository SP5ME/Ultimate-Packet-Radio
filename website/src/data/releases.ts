// SPDX-License-Identifier: GPL-3.0-only
import releaseFeed from './release-feed.json';
export const repository = 'https://github.com/SP5ME/Ultimate-Packet-Radio';

// Build with PUBLIC_UPR_DOWNLOADS_ENABLED=true only after the release files are in place.
// Relative links work on the private Alpine preview and later behind Nginx Proxy Manager.
export const downloadsEnabled = import.meta.env.PUBLIC_UPR_DOWNLOADS_ENABLED === 'true';
export const downloadBase = downloadsEnabled ? '/downloads' : 'https://downloads.upr.example';

export const products = [
  {
    id: 'terminal',
    name: 'UPR Terminal',
    version: releaseFeed.terminal.version,
    screenshot: '/screenshots/terminal.webp',
    packages: [
      { platform: 'Windows', arch: 'x64', format: 'EXE', file: 'UPR-Terminal-Windows-x64-setup.exe' },
      { platform: 'Linux', arch: 'x86_64', format: 'DEB', file: 'upr-terminal-linux-amd64.deb' },
      { platform: 'macOS', arch: 'Apple Silicon', format: 'DMG', file: 'UPR-Terminal-macOS-arm64.dmg' },
    ],
  },
  {
    id: 'station',
    name: 'UPR Station',
    version: releaseFeed.station.version,
    screenshot: '/screenshots/station.webp',
    packages: [
      { platform: 'Linux', arch: 'x86_64', format: 'TAR.GZ', file: 'upr-station-x86_64.tar.gz' },
      { platform: 'Linux', arch: 'ARM64', format: 'TAR.GZ', file: 'upr-station-aarch64.tar.gz' },
      { platform: 'Linux', arch: 'ARMv7 hard-float', format: 'TAR.GZ', file: 'upr-station-armv7.tar.gz' },
    ],
  },
] as const;

const curatedHistory = [
  {
    version: '0.1.8',
    date: '2026-12-20',
    changes: [
      { products: ['station'], pl: 'Nowa instalacja tworzy konto admin z hasłem packet i uruchamia panel lokalnie. Aktualizacja zachowuje konto, dane i adres nasłuchu.', en: 'Fresh installations use admin / packet and a local-only web panel. Updates preserve the account, data and listen address.' },
    ],
  },
  {
    version: '0.1.7',
    date: '2026-12-20',
    changes: [
      { products: ['terminal', 'station'], pl: 'Ustawienia zachowują edycję między sekcjami i pytają o zapis przed opuszczeniem widoku. Mail Beacon obsługuje ogłoszenia oczekującej poczty.', en: 'Settings retain edits between sections and prompt before leaving. Mail Beacon handles pending-mail announcements.' },
      { products: ['station'], pl: 'Nowa instalacja udostępnia panel w sieci lokalnej z kontem admin / packet.', en: 'Fresh installations expose the web panel on the local network with admin / packet credentials.' },
    ],
  },
  {
    version: '0.1.6',
    date: '2026-12-19',
    changes: [
      { products: ['terminal', 'station'], pl: 'Dodano test AX.25 TEST z trasą digi, ponowne łączenie wybranego TNC i oznaczenia ruchu proxy w Monitorze.', en: 'Added routed AX.25 TEST, reconnect for a selected TNC and proxy traffic indicators in Monitor.' },
    ],
  },
  {
    version: '0.1.5',
    date: '2026-12-18',
    changes: [
      { products: ['terminal', 'station'], pl: 'Pierwsze wspólne wydanie obu programów z uzupełnionym Monitorem w językach polskim i angielskim.', en: 'First joint release of both applications, with Polish and English Monitor improvements.' },
      { products: ['station'], pl: 'Dodano instalator z weryfikacją SHA-256.', en: 'Added an installer with SHA-256 verification.' },
    ],
  },
] as const;

export const history = [
  ...releaseFeed.history.map((entry) => curatedHistory.find((curated) => curated.version === entry.version) ?? entry),
  ...curatedHistory.filter((entry) => !releaseFeed.history.some((generated) => generated.version === entry.version)),
].sort((a, b) => Date.parse(b.date) - Date.parse(a.date) || b.version.localeCompare(a.version, undefined, { numeric: true }));

export function downloadUrl(product: typeof products[number], file: string) {
  return `${downloadBase}/${product.id}/v${product.version}/${file}`;
}
