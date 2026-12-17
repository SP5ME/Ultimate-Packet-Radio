// SPDX-License-Identifier: GPL-3.0-only
// UPR Station and Terminal, adapted from the original UPR operator workflow.
'use strict';
const $ = id => document.getElementById(id);
let token = new URLSearchParams(location.hash.slice(1)).get('token') || sessionStorage.getItem('token');
if (location.hash) history.replaceState(null, '', location.pathname);
let data, base, words, view = 'terminal', remote = '', ui = false;
let paused = false, cleared = 0, pending = false, reading = false;
const t = key => words[key] || base[key] || key;
function language() {
  words = $('lang').value === 'pl' ? polish : base;
  document.documentElement.lang = $('lang').value;
  document.querySelectorAll('[data-i18n]').forEach(el => el.textContent = t(el.dataset.i18n));
  $('message').placeholder = t('message');
  $('message').setAttribute('aria-label', t('message'));
  $('address').textContent = t($('kind').value);
  $('speed').hidden = $('kind').value !== 'serial';
  $('heading').textContent = t(view);
  $('pause').textContent = paused ? t('resume') : t('pause');
  if (data) render();
}

function show(next) {
  view = next;
  for (const button of document.querySelectorAll('[data-view]')) {
    const active = next === button.dataset.view;
    $(button.dataset.view).hidden = !active;
    if (active) button.setAttribute('aria-current', 'page');
    else button.removeAttribute('aria-current');
  }
  $('heading').textContent = t(next);
}
function select(call, connectionless) {
  if (call !== remote || ui !== connectionless) {
    $('message').value = '';
    cleared = 0;
  }
  remote = call;
  ui = connectionless;
  show('terminal');
  render();
  $('message').focus();
}
function dial(call = '') {
  $('remote').value = call;
  $('dial').showModal();
}
function button(label, fn) {
  const item = document.createElement('button');
  item.textContent = label;
  item.onclick = fn;
  return item;
}

function lines(box, records, hint) {
  const key = JSON.stringify([hint, records]);
  if (box.dataset.last === key) return;
  box.dataset.last = key;
  const follow = box.scrollHeight - box.clientHeight - box.scrollTop < 10;
  box.replaceChildren();
  if (!records.length) box.textContent = hint;
  for (const row of records) {
    const line = document.createElement('div');
    line.className = row.kind;
    line.textContent = [row.seq, row.kind.toUpperCase(), row.remote, row.text].join('  ');
    box.append(line);
  }
  if (follow) box.scrollTop = box.scrollHeight;
}

function render() {
  const online = data.status === 'online';
  $('status').className = online ? 'online' : '';
  $('status').textContent = t(data.status);
  $('call').textContent = data.call || '—';
  $('route').textContent = [data.kind.toUpperCase(), data.endpoint, data.port].join(' · ');
  $('count').textContent = data.heard.length;
  $('setup').querySelector('button').disabled = pending || data.status !== 'off';
  $('enableBeacon').disabled = pending || !online || !!data.beacon;
  $('stopBeacon').disabled = pending || !data.beacon;
  $('activeBeacon').hidden = !data.beacon;
  $('new').disabled = !online || pending;
  $('stop').disabled = data.status === 'off' || pending;
  const session = !ui && data.sessions.find(s => s.remote === remote);
  $('tabs').replaceChildren(...data.sessions.map(s => {
    const tab = button(s.remote, () => select(s.remote, false));
    if (session === s) tab.setAttribute('aria-current', 'true');
    return tab;
  }));
  $('peer').textContent = remote || t('empty');
  $('state').textContent = ui ? 'UI' : session ? t(session.state) : remote ? t('empty') : '';
  $('disconnect').hidden = !session;
  $('disconnect').disabled = pending;
  $('message').disabled = $('send').querySelector('button').disabled =
    pending || !online || (!ui && session?.state !== 'connected');
  $('recent').replaceChildren();
  $('rows').replaceChildren();
  data.heard.forEach(({call, count, age}, i) => {
    const link = () => dial(call);
    if (i < 5) $('recent').append(button(call, link));
    const row = $('rows').insertRow();
    row.insertCell().append(button(call, link));
    row.insertCell().textContent = count;
    row.insertCell().textContent = age;
  });
  const frame = e => ['rx', 'tx'].includes(e.kind);
  lines($('chat'), data.log.filter(e => !frame(e) && e.seq > cleared &&
    (!e.remote || e.remote === remote || e.kind === 'ui' || e.kind === 'error')), remote ? '' : t('hint'));
  if (!paused) lines($('frames'), data.log.filter(frame), '');
}

function lock(message = '') {
  token = null;
  sessionStorage.removeItem('token');
  $('authError').textContent = message;
  $('dial').close();
  if (!$('login').open) $('login').showModal();
}

async function request(path, body) {
  const secret = token;
  const result = await fetch('/api/' + path, {
    method: body ? 'POST' : 'GET', cache: 'no-store', redirect: 'error',
    headers: { Authorization: 'Bearer ' + secret, 'Content-Type': 'application/json' },
    body: body && JSON.stringify(body), signal: AbortSignal.timeout(6000),
  });
  if (secret !== token) throw new Error();
  if (result.status === 401) lock(t('denied'));
  if (!result.ok) throw new Error(String(result.status));
  return result;
}
function error(err) {
  const message = err.message === '400' ? t('invalid') : err.message === '409' ? t('conflict') : t('failed');
  if ($('login').open && err.message !== '401') $('authError').textContent = message;
  $('error').hidden = false;
  $('error').textContent = message;
}

async function poll() {
  if (!token || reading || pending) return;
  reading = true;
  try {
    const state = await (await request('state')).json();
    if (!token || pending) return;
    if (!data) {
      $('product').textContent = state.product === 'station' ? 'Station' : 'Terminal';
      document.title = 'UPR ' + $('product').textContent;
      $('lang').value = localStorage.getItem(state.product + '.lang') === 'pl' ? 'pl' : 'en';
      $('local').value = state.call;
      for (const key of ['endpoint', 'kind', 'port', 'baud']) $(key).value = state[key];
      if (!$('baud').value) $('baud').value = '9600';
      language();
      if (!state.endpoint || !state.call) show('settings');
    }
    data = state;
    sessionStorage.setItem('token', token);
    if ($('login').open) {
      $('login').close();
      $('error').hidden = true;
    }
    render();
  } catch (e) { error(e); }
  finally { reading = false; }
}

async function command(payload) {
  if (pending) return false;
  pending = true;
  $('error').hidden = true;
  render();
  try {
    await request('command', payload);
    return true;
  } catch (e) {
    error(e);
    return false;
  } finally {
    pending = false;
    render();
    await poll();
  }
}

// Radio actions require an explicit button press, never implicit form submission.
for (const id of ['setup', 'connect', 'send', 'beacon']) {
  $(id).onkeydown = event => {
    if (event.key === 'Enter' && event.target instanceof HTMLInputElement) event.preventDefault();
  };
}
for (const el of document.querySelectorAll('[data-view]')) el.onclick = () => show(el.dataset.view);
$('configure').onclick = () => show('settings');
$('more').onclick = () => show('heard');
$('new').onclick = () => dial();
$('cancel').onclick = () => $('dial').close();
$('pause').onclick = () => { paused = !paused; language(); };
$('clear').onclick = () => { cleared = data.log.at(-1)?.seq || 0; render(); };
$('kind').onchange = language;
$('lang').onchange = () => {
  localStorage.setItem(data.product + '.lang', $('lang').value);
  language();
};
$('setup').onsubmit = async e => {
  e.preventDefault();
  const port = $('port').valueAsNumber;
  const baud = Number($('baud').value);
  if (!Number.isInteger(port) || port < 0 || port > 15 || !baud) return error(new Error('400'));
  if (await command({action:'configure', call:$('local').value.trim().toUpperCase(),
      kind:$('kind').value, endpoint:$('endpoint').value.trim(), port, baud})) show('terminal');
};
$('beacon').onsubmit = e => {
  e.preventDefault();
  command({action:'beacon', remote:$('destination').value.trim().toUpperCase(),
    text:$('announcement').value, seconds:$('seconds').valueAsNumber});
};
$('stopBeacon').onclick = () => command({action:'stopBeacon'});
$('stop').onclick = () => command({action:'stop'});
$('disconnect').onclick = () => command({action:'disconnect', remote});
$('connect').onsubmit = async e => {
  e.preventDefault();
  const call = $('remote').value.trim().toUpperCase().replace(/-00?$/, '').replace(/-0([1-9])$/, '-$1');
  if (!call) return;
  const connectionless = $('mode').value === 'ui';
  $('dial').close();
  if (connectionless || await command({action:$('mode').value, remote:call})) select(call, connectionless);
};
$('send').onsubmit = async e => {
  e.preventDefault();
  const text = $('message').value;
  const target = remote;
  if (await command({action:ui ? 'ui' : 'send', remote, text}) && target === remote) $('message').value = '';
  $('message').focus();
};
$('logout').onclick = () => { lock(); location.reload(); };
$('login').oncancel = e => e.preventDefault();
$('unlock').onsubmit = e => {
  e.preventDefault();
  token = $('token').value.trim();
  $('token').value = '';
  poll();
};

let polish;
async function start() {
  $('login').showModal();
  base = await (await fetch('/en.json')).json();
  polish = await fetch('/pl.json').then(r => r.json()).catch(() => base);
  language();
  if (token) await poll();
  setInterval(poll, 1000);
}
start();
