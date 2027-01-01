// SPDX-License-Identifier: GPL-3.0-only
// Shared, profile-scoped setup and read-only tour for Terminal and Station.
(() => {
  let checked = false, checking = false, opening = false;
  const label = key => state.catalog['onboarding.' + key] || key;
  const button = (key, action, primary = false) => {
    const el = node('button', 'button ' + (primary ? 'primary' : 'secondary'), label(key));
    el.dataset.uprText = 'onboarding.' + key;
    el.type = 'button'; el.onclick = action; return el;
  };
  function shell(title) {
    const dialog = node('dialog', 'onboarding-dialog');
    dialog.id = 'onboarding-dialog';
    const heading = node('h2', '', label(title)); heading.id = 'onboarding-title';
    dialog.setAttribute('aria-labelledby', heading.id);
    const content = node('div', 'onboarding-content');
    const error = node('p', 'error'); error.setAttribute('role', 'alert');
    const actions = node('div', 'actions');
    dialog.append(heading, content, error, actions);
    document.body.append(dialog);
    dialog.addEventListener('close', () => dialog.remove(), {once: true});
    dialog.showModal();
    return {dialog, heading, content, error, actions};
  }
  async function remember(stage, status) {
    await request('onboarding/save', {body: {stage, status}});
  }
  function addField(parent, draft, key, title, type = 'text', options) {
    const wrap = node('label', 'onboarding-field');
    wrap.append(node('span', '', label(title)));
    const input = node(options ? 'select' : 'input'); input.id = 'onboarding-' + key;
    if (options) for (const [value, text] of options) {
      const option = node('option', '', text); option.value = value; input.append(option);
    }
    else input.type = type;
    if (type === 'checkbox') input.checked = !!draft[key]; else input.value = draft[key];
    input.addEventListener('input', () => { draft[key] = type === 'checkbox' ? input.checked : input.value; });
    wrap.append(input); parent.append(wrap); return input;
  }
  function configText(raw, values) {
    const remaining = raw.split('\n').filter(line => !Object.hasOwn(values, line.split('=')[0].trim()));
    for (const [key, value] of Object.entries(values)) {
      if (/[\r\n#]/.test(String(value))) throw Error(label('invalidValue'));
      remaining.push(key + '=' + value);
    }
    return remaining.join('\n') + '\n';
  }
  async function setup() {
    if (opening || $('onboarding-dialog')) return;
    if (settingsDirty()) { toast(label('unsaved')); return; }
    if (activeSessions()) { toast(label('activeSessions')); return; }
    opening = true;
    let details, original;
    try { [details, original] = await Promise.all([request('config/details'), request('config')]); }
    finally { opening = false; }
    const fresh = !details.callsign;
    const first = details.interfaces[0];
    const draft = {
      callsign: details.callsign, myname: details.myname, locator: details.locator,
      language: details.language, transport: first?.transport || 'tcp',
      endpoint: fresh ? '' : first?.endpoint || '', baud: first?.baud || 9600,
      port: first?.port || 0, defer: true,
      mailbox: details.mailboxEnabled, mailboxCall: details.mailboxCall,
      yapp: details.yappEnabled, accept: fresh ? false : details.accept,
      layout: state.sessionLayout
    };
    const ui = shell('setup'); let step = 0, busy = false, saved = false;
    let captureTnc = () => {}, stopTnc = () => {};
    const steps = ['identity', 'tnc', 'services', 'appearance', 'review'];
    function text() {
      captureTnc();
      const values = {callsign: draft.callsign.trim().toUpperCase(), myname: draft.myname.trim(),
        locator: draft.locator.trim().toUpperCase(), language: draft.language,
        mailbox_enabled: draft.mailbox, mailbox_callsign: draft.mailboxCall.trim().toUpperCase(),
        yapp_enabled: draft.yapp, accept_incoming: draft.accept};
      if (!values.callsign) throw Error(label('callsignRequired'));
      if (fresh) {
        // Never activate a radio transport or automatic transmission from setup.
        values.beacon_enabled = false; values.digipeat_enabled = false;
        for (const item of details.interfaces) {
          let endpoint = item.transport === 'serial' ? `serial:${item.endpoint}@${item.baud}` :
            item.transport === 'ble' ? `ble:${item.endpoint}` : item.endpoint;
          let port = item.port;
          if (item === first && !draft.defer) {
            if (!draft.endpoint.trim() || /[,\r\n#]/.test(draft.endpoint)) throw Error(label('endpointRequired'));
            endpoint = draft.transport === 'serial' ? `serial:${draft.endpoint.trim()}@${draft.baud}` :
              draft.transport === 'ble' ? `ble:${draft.endpoint.trim()}` : draft.endpoint.trim();
            port = draft.port;
          }
          values['interface_' + item.name] = `${endpoint},${port},${item.priority},false,${item.description}`;
          values['beacon_interface_' + item.name] = 'false,';
        }
      }
      return configText(original, values);
    }
    async function run(action) {
      if (busy) return;
      busy = true; ui.actions.inert = true; ui.error.textContent = '';
      try { await action(); } catch (error) { ui.error.textContent = error.message; }
      finally { busy = false; ui.actions.inert = false; }
    }
    async function leave() {
      await stopTnc();
      await remember('setup', saved ? 'completed' : 'skipped');
      ui.dialog.close();
      ui.dialog.remove();
      await loadLanguage(saved ? draft.language : details.language);
      await tutorial();
    }
    ui.dialog.addEventListener('cancel', event => { event.preventDefault(); run(leave); });
    function draw() {
      captureTnc(); stopTnc(); captureTnc = () => {}; stopTnc = () => {};
      ui.content.replaceChildren(); ui.actions.replaceChildren();
      ui.heading.textContent = label('setup') + ` · ${step + 1}/${steps.length}`;
      ui.content.append(node('h3', '', label(steps[step])));
      if (step === 0) {
        const language = addField(ui.content, draft, 'language', 'language', 'text', [['en', 'English'], ['pl', 'Polski']]);
        language.onchange = () => run(async () => { await loadLanguage(draft.language); draw(); });
        addField(ui.content, draft, 'callsign', 'callsign').maxLength = 9;
        addField(ui.content, draft, 'myname', 'operator').maxLength = 80;
        addField(ui.content, draft, 'locator', 'locator').maxLength = 8;
      } else if (step === 1) {
        ui.content.append(node('p', '', label(fresh ? 'tncHelp' : 'tncExisting')));
        if (fresh) {
          addField(ui.content, draft, 'defer', 'defer', 'checkbox').onchange = draw;
          if (!draft.defer) {
            const card = node('div', 'onboarding-tnc'), grid = node('div', 'form-grid');
            card.append(grid); ui.content.append(card);
            const transport = addField(grid, draft, 'transport', 'transport', 'text', [['tcp', 'KISS TCP/IP'], ['serial', 'Serial / USB'], ['ble', 'KISS BLE']]);
            const endpoint = addField(grid, draft, 'endpoint', 'endpoint');
            const devices = node('select', 'if-device-select'); endpoint.parentElement.append(devices);
            const baud = addField(grid, draft, 'baud', 'baud', 'text', serialBaudRates.map(rate => [rate, String(rate)])); baud.className = 'if-baud';
            const port = addField(grid, draft, 'port', 'port', 'number'); port.min = 0; port.max = 15;
            // Reuse the production TCP probe, serial picker and BLE/GATT scanner.
            setupTnc(card, transport, endpoint, devices);
            const sync = () => { card.tnc.sync(); endpoint.removeAttribute('placeholder'); };
            transport.onchange = sync; sync();
            captureTnc = () => {
              draft.transport = transport.value; draft.endpoint = endpoint.value;
              draft.baud = baud.value; draft.port = port.value;
            };
            stopTnc = () => card.tnc.stop();
          }
        }
      } else if (step === 2) {
        addField(ui.content, draft, 'accept', 'accept', 'checkbox');
        addField(ui.content, draft, 'mailbox', 'mailbox', 'checkbox').onchange = draw;
        addField(ui.content, draft, 'yapp', 'yapp', 'checkbox');
        if (draft.mailbox) addField(ui.content, draft, 'mailboxCall', 'mailboxCall').maxLength = 9;
        ui.content.append(node('p', '', label('servicesHelp')));
      } else if (step === 3) {
        addField(ui.content, draft, 'layout', 'layout', 'text', [['classic', label('classic')], ['modern', label('modern')]]);
        ui.content.append(node('p', '', label('appearanceHelp')));
      } else {
        const summary = node('dl', 'onboarding-summary');
        for (const [name, value] of [['callsign', draft.callsign], ['operator', draft.myname], ['locator', draft.locator],
          ['language', draft.language], ['tnc', fresh ? label('tncDisabled') : label('unchanged')],
          ['mailbox', label(draft.mailbox ? 'enabled' : 'disabled')], ['yapp', label(draft.yapp ? 'enabled' : 'disabled')],
          ['accept', label(draft.accept ? 'enabled' : 'disabled')], ['layout', label(draft.layout)]]) {
          summary.append(node('dt', '', label(name)), node('dd', '', value || '—'));
        }
        if (fresh && !draft.defer) {
          summary.append(node('dt', '', label('transport')), node('dd', '', draft.transport.toUpperCase()),
            node('dt', '', label('endpoint')), node('dd', '', endpointLabelText(draft.endpoint)),
            node('dt', '', label('port')), node('dd', '', String(draft.port)));
        }
        ui.content.append(summary, node('p', '', label('reviewHelp')));
      }
      if (!saved) ui.actions.append(button('skip', () => run(leave)));
      if (step && !saved) ui.actions.append(button('back', () => { step--; draw(); }));
      ui.actions.append(button(saved ? 'finish' : step === 4 ? 'save' : 'next', () => run(async () => {
        if (step === 0 && !draft.callsign.trim()) throw Error(label('callsignRequired'));
        if (step === 3) await request('config/check', {body: {text: text(), expected: original}});
        if (step < 4) { step++; draw(); return; }
        if (!saved) {
          await request('config/save', {body: {text: text(), expected: original}});
          saved = true;
          draw();
        }
        await loadSettings(); savedSettings = settingsDraft();
        document.querySelector(`[data-session-layout="${draft.layout}"]`)?.click();
        await leave();
      }), true));
      ui.content.querySelector('input,select')?.focus();
    }
    draw();
  }
  async function tutorial() {
    if ($('onboarding-dialog')) return;
    const ui = shell('tutorial'); let step = 0, busy = false;
    const topics = ['welcome', 'interfaces', 'sessions', 'delivery', 'heard', 'monitor', 'services', 'settings'];
    const selectors = ['.sidebar', '[data-view="interfaces"]', '[data-view="terminal"]', '[data-view="terminal"]',
      '[data-view="heard"]', '[data-view="monitor"]', '[data-view="mail"]', '[data-view="settings"]'];
    function highlight() {
      document.querySelectorAll('.onboarding-highlight').forEach(el => el.classList.remove('onboarding-highlight'));
      document.querySelector(selectors[step])?.classList.add('onboarding-highlight');
    }
    async function finish(status) {
      if (busy) return;
      busy = true; ui.actions.inert = true;
      try {
        await remember('tutorial', status);
        document.querySelectorAll('.onboarding-highlight').forEach(el => el.classList.remove('onboarding-highlight'));
        ui.dialog.close();
      } catch (error) { ui.error.textContent = error.message; }
      finally { busy = false; ui.actions.inert = false; }
    }
    ui.dialog.addEventListener('cancel', event => { event.preventDefault(); finish('skipped'); });
    function draw() {
      ui.heading.textContent = label('tutorial') + ` · ${step + 1}/${topics.length}`;
      ui.content.replaceChildren(node('h3', '', label('tour.' + topics[step] + '.title')),
        node('p', '', label('tour.' + topics[step] + '.body')));
      ui.actions.replaceChildren(button('skip', () => finish('skipped')));
      if (step) ui.actions.append(button('back', () => { step--; draw(); }));
      ui.actions.append(button(step === topics.length - 1 ? 'finish' : 'next', () => {
        if (step === topics.length - 1) finish('completed'); else { step++; draw(); }
      }, true));
      highlight();
    }
    draw();
  }
  async function ready() {
    const target = document.querySelector('[data-application-panel="transfer"]');
    if (target && !$('onboarding-launchers')) {
      const section = node('section'); section.id = 'onboarding-launchers';
      section.append(button('setup', () => guard(setup)), button('tutorial', () => guard(tutorial)));
      const intro = target.querySelector(':scope > .application-intro');
      if (intro) intro.after(section);
      else target.prepend(section);
    }
    if (checked || checking || !state.language) return;
    checking = true;
    try {
      const status = await request('onboarding/status');
      checked = true;
      if (status.setup === 'pending') await setup();
      else if (status.tutorial === 'pending') await tutorial();
    } catch (error) {
      // Only called after an authenticated snapshot; never overwrite invalid state.
      checked = true;
      toast(error.message);
    } finally { checking = false; }
  }
  window.uprOnboarding = {ready, setup, tutorial};
  if (state.snapshot) ready();
})();
