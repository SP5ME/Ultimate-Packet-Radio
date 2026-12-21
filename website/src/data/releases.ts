// SPDX-License-Identifier: GPL-3.0-only
export const repository = 'https://github.com/SP5ME/Ultimate-Packet-Radio';

// Reserved example domain. Replace the origin and review all paths before enabling downloads.
export const downloadOrigin = 'https://downloads.upr.example';
export const downloadsEnabled = false;

const origin = new URL(downloadOrigin);
if (origin.protocol !== 'https:' || origin.origin !== downloadOrigin) {
  throw new Error('Download origin must be a bare HTTPS origin.');
}
if (downloadsEnabled && origin.hostname.endsWith('.example')) {
  throw new Error('Replace the placeholder domain before enabling downloads.');
}

export const products = [
  {
    id: 'terminal',
    name: 'UPR Terminal',
    version: '0.1.7',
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
    version: '0.1.8',
    screenshot: '/screenshots/station.webp',
    packages: [
      { platform: 'Linux', arch: 'x86_64', format: 'TAR.GZ', file: 'upr-station-x86_64.tar.gz' },
      { platform: 'Linux', arch: 'ARM64', format: 'TAR.GZ', file: 'upr-station-aarch64.tar.gz' },
      { platform: 'Linux', arch: 'ARMv7 hard-float', format: 'TAR.GZ', file: 'upr-station-armv7.tar.gz' },
    ],
  },
] as const;

export const history = [
  {
    version: '0.1.8',
    product: 'Station',
    date: '2026-12-20',
    pl: 'Świeża instalacja tworzy konto operatora z dobrowolną zmianą hasła. Dodano instrukcje instalacji i aktualizacji dla systemd oraz Alpine OpenRC.',
    en: 'Fresh installations create an operator account with an optional password change. Added installation and update instructions for systemd and Alpine OpenRC.',
  },
  {
    version: '0.1.7',
    product: 'Terminal · Station',
    date: '2026-12-20',
    pl: 'Ustawienia zachowują edycję między sekcjami i proszą o decyzję przed opuszczeniem widoku. Ulepszono alerty Mail Beacon.',
    en: 'Settings retain edits between sections and ask before leaving. Improved Mail Beacon alerts.',
  },
  {
    version: '0.1.6',
    product: 'Terminal · Station',
    date: '2026-12-19',
    pl: 'Dodano test AX.25 TEST z trasą digi, ponowne łączenie pojedynczego TNC i oznaczenia ruchu proxy w Monitorze.',
    en: 'Added routed AX.25 TEST, per-interface TNC reconnect and proxy traffic indicators in Monitor.',
  },
  {
    version: '0.1.5',
    product: 'Terminal · Station',
    date: '2026-12-18',
    pl: 'Wspólne wydanie Terminala i Station, instalator Station oraz poprawki Monitora w językach polskim i angielskim.',
    en: 'Joint Terminal and Station release, Station installer and Monitor improvements in Polish and English.',
  },
] as const;

export function downloadUrl(product: typeof products[number], file: string) {
  return `${downloadOrigin}/${product.id}/v${product.version}/${file}`;
}
