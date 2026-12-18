// SPDX-License-Identifier: GPL-3.0-only
const { strict: assert } = require('node:assert');
const fs = require('node:fs');
const vm = require('node:vm');
const origin = 'http://127.0.0.1:8500';
const source = fs.readFileSync('src/bridge.js', 'utf8')
  .replace('__UPR_ORIGIN__', JSON.stringify(origin))
  .replace('__UPR_BEARER__', '"private"');
function init(actualOrigin) {
  const window = { fetch: request => request };
  vm.runInNewContext(source, { window, location: { origin: actualOrigin }, Request, URL });
  return window;
}
const local = init(origin);
assert.equal(local.__UPR_DESKTOP__, true);
const request = local.fetch(origin + '/api/send', {
  method: 'POST', headers: { 'X-Station-Request': '1' }, body: 'test'
});
assert.equal(request.headers.get('authorization'), 'Bearer private');
assert.equal(request.headers.get('x-station-request'), '1');
assert.equal(request.redirect, 'error');
assert.equal(request.method, 'POST');
for (const other of [origin + '/', 'http://127.0.0.1:8501/api/send', 'https://example.org/api/send']) {
  assert.equal(local.fetch(other).headers.get('authorization'), null);
}
assert.equal(init('https://example.org').__UPR_DESKTOP__, undefined);
