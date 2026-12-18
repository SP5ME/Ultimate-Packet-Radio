// SPDX-License-Identifier: GPL-3.0-only
// Executed before page scripts, for the lifetime of this WebView only.
(() => {
  if (location.origin !== __UPR_ORIGIN__) return;
  window.__UPR_DESKTOP__ = true;
  const send = window.fetch.bind(window);
  const local = location.origin;
  window.fetch = (input, init) => {
    const request = new Request(input, init);
    const url = new URL(request.url);
    if (url.origin !== local || !url.pathname.startsWith('/api/')) return send(request);
    request.headers.set('Authorization', 'Bearer ' + __UPR_BEARER__);
    return send(new Request(request, {redirect: 'error'}));
  };
})();
