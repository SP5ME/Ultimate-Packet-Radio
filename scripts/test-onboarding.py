# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the shared wizard against a real radio_host, without radio traffic.

Build upr-runtime's radio_host example for either product first. Optionally set
UPR_TEST_HOST to a separately built example to test both products in one run.
"""
import json
import os
from pathlib import Path
import secrets
import select
import shutil
import subprocess
import tempfile
from urllib.request import Request, urlopen

from playwright.sync_api import expect, sync_playwright

root = Path(__file__).resolve().parents[1]
host = Path(os.environ.get("UPR_TEST_HOST", root / "target/debug/examples/radio_host"))
bridge = (root / "apps/desktop/src/bridge.js").read_text()
initial = "check_updates=false\ninterface_SETUP=127.0.0.1:19999,0,0,false,\nbeacon_enabled=false\ndigipeat_enabled=false\n"


def run_profile(browser, configured):
    with tempfile.TemporaryDirectory(prefix="upr-onboarding-") as work:
        data = Path(work) / "data"
        data.mkdir()
        config = data / "station.conf"
        config.write_text(initial + ("callsign=TEST-1\nmyname=Existing\n" if configured else ""))
        before = config.read_text()
        token = secrets.token_hex(32)
        proc = subprocess.Popen([str(host)], cwd=work, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, text=True,
                                env={**os.environ, "STATION_TOKEN": token})
        # Script injection drives the test, not the shipped CSP configuration.
        context = browser.new_context(viewport={"width": 1100, "height": 720}, bypass_csp=True)
        try:
            assert select.select([proc.stdout], [], [], 15)[0], "Host startup timeout"
            line = proc.stdout.readline().strip()
            assert line.startswith("UPR radio: http://"), line
            url = line.split()[-1]
            # The onboarding API must not bypass operator/private-host access.
            with browser.new_context(bypass_csp=True) as anonymous:
                denied = anonymous.request.post(url + '/api/onboarding/status',
                                                headers={'X-Station-Request': '1'})
                assert denied.status in (401, 403), denied.status
                visitor = anonymous.new_page()
                visitor.goto(url)
                expect(visitor.locator('#onboarding-dialog')).to_have_count(0)
                if visitor.locator('.brand-project').inner_text() == 'Station':
                    expect(visitor.locator('#token-dialog')).to_be_visible()
                    visitor.locator('#token-login').fill('admin')
                    visitor.locator('#token').fill('packet')
                    visitor.locator('#token-form button').click()
                    visitor.wait_for_function('state.language && state.snapshot && window.uprOnboarding')
                    if not configured:
                        expect(visitor.locator('#onboarding-dialog')).to_be_visible()
            context.add_init_script(script=bridge.replace("__UPR_ORIGIN__", json.dumps(url))
                                    .replace("__UPR_BEARER__", json.dumps(token)))
            page = context.new_page()
            errors = []
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.goto(url)
            page.wait_for_function("state.language && state.snapshot && window.uprOnboarding")
            dialog = page.locator("#onboarding-dialog")

            if configured:
                # Upgrade: no onboarding is forced on an existing station.
                page.wait_for_function("document.querySelector('#server-light.online')")
                expect(dialog).to_have_count(0)
                page.evaluate("uprOnboarding.setup()")
                expect(dialog).to_be_visible()
                expect(page.locator("#onboarding-callsign")).to_have_value("TEST-1")
                page.locator("#onboarding-myname").fill("Discard this")
                dialog.get_by_role("button", name="Skip", exact=True).click()
                expect(dialog).to_contain_text("Quick guide")
                dialog.get_by_role("button", name="Skip", exact=True).click()
                expect(dialog).to_have_count(0)
                assert config.read_text() == before
            else:
                expect(dialog).to_be_visible()
                expect(page.locator("#onboarding-callsign")).to_have_value("")
                dialog.get_by_role("button", name="Next", exact=True).click()
                expect(dialog.locator('[role="alert"]')).to_contain_text("callsign")
                page.locator("#onboarding-callsign").fill("TEST-2")
                page.locator("#onboarding-myname").fill("Draft only")
                page.locator("#onboarding-language").select_option("pl")
                expect(dialog).to_contain_text("Twoja stacja")
                assert config.read_text() == before
                # Skip discards the draft and still offers the optional guide.
                dialog.get_by_role("button", name="Pomiń", exact=True).click()
                expect(dialog).to_contain_text("Quick guide")
                dialog.get_by_role("button", name="Skip", exact=True).click()
                expect(dialog).to_have_count(0)
                page.reload()
                page.wait_for_function("state.language && state.snapshot && window.uprOnboarding")
                expect(dialog).to_have_count(0)
                assert config.read_text() == before
                assert page.evaluate("request('onboarding/status')") == {"setup": "skipped", "tutorial": "skipped"}

                # Reopen through the actual Application / Configuration controls.
                page.evaluate("showView('settings')")
                page.wait_for_function('savedSettings !== null')
                page.wait_for_selector('#onboarding-launchers', state='attached')
                page.locator('#settings-tabs').get_by_role('button', name='Application', exact=True).click()
                page.locator('[data-application-tab="transfer"]').click()
                assert page.locator('#settings-language').evaluate("e => e.tagName === 'SELECT' && [...e.options].some(o => o.value === 'pl')")
                baud = page.locator('#interface-forms .if-baud').first
                assert baud.evaluate("e => e.tagName === 'SELECT' && e.value === '9600' && e.options.length === 8")
                assert not page.evaluate('settingsDirty()'), page.evaluate('({before:JSON.parse(savedSettings),after:JSON.parse(settingsDraft())})')
                page.locator('#onboarding-launchers').get_by_role('button', name='First-run setup').click()
                expect(dialog).to_be_visible()
                page.locator('#onboarding-callsign').fill('TEST-2')
                page.locator('#onboarding-myname').fill('Operator')
                dialog.get_by_role('button', name='Next', exact=True).click()
                page.locator('#onboarding-defer').uncheck()
                page.locator('#onboarding-endpoint').fill('127.0.0.1:19998')
                dialog.get_by_role('button', name='Next', exact=True).click()
                page.locator('#onboarding-mailbox').check()
                page.locator('#onboarding-mailboxCall').fill('TEST-3')
                page.locator('#onboarding-yapp').check()
                dialog.get_by_role('button', name='Next', exact=True).click()
                page.locator('#onboarding-layout').select_option('modern')
                dialog.get_by_role('button', name='Next', exact=True).click()
                expect(dialog).to_contain_text('Review settings')
                # Keep navigation accessible on a small screen.
                page.set_viewport_size({'width': 390, 'height': 640})
                save = dialog.get_by_role('button', name='Save and continue')
                expect(save).to_be_in_viewport()
                assert config.read_text() == before
                save.click()
                expect(dialog).to_contain_text('Quick guide')
                details = page.evaluate("request('config/details')")
                assert details['callsign'] == 'TEST-2'
                assert details['mailboxEnabled'] and details['mailboxCall'] == 'TEST-3'
                assert details['yappEnabled']
                assert not details['beacon'] and not details['digipeat']
                assert details['interfaces'][0]['endpoint'] == '127.0.0.1:19998'
                assert not any(i['enabled'] for i in details['interfaces'])
                assert page.evaluate('state.sessionLayout') == 'modern'
                assert page.evaluate("request('state', {method:'GET'})")["tx"] == 0
                for _ in range(7):
                    dialog.get_by_role('button', name='Next', exact=True).click()
                dialog.get_by_role('button', name='Finish', exact=True).click()
                expect(dialog).to_have_count(0)
                assert page.evaluate("request('onboarding/status')") == {'setup': 'completed', 'tutorial': 'completed'}
                # A second browser session uses server-side state, not localStorage.
                second_context = browser.new_context(bypass_csp=True)
                second_context.add_init_script(script=bridge.replace('__UPR_ORIGIN__', json.dumps(url))
                                               .replace('__UPR_BEARER__', json.dumps(token)))
                page2 = second_context.new_page()
                page2.goto(url)
                page2.wait_for_function("state.language && state.snapshot && window.uprOnboarding")
                expect(page2.locator('#onboarding-dialog')).to_have_count(0)
                second_context.close()
            assert not errors, errors
            # Restart the engine itself, retaining the profile but changing its port.
            context.close()
            proc.terminate()
            proc.wait(timeout=5)
            proc = subprocess.Popen([str(host)], cwd=work, stdout=subprocess.PIPE,
                                    stderr=subprocess.PIPE, text=True,
                                    env={**os.environ, 'STATION_TOKEN': token})
            assert select.select([proc.stdout], [], [], 15)[0], 'Host restart timeout'
            restarted_url = proc.stdout.readline().strip().split()[-1]
            check = Request(restarted_url + '/api/onboarding/status', data=b'',
                            headers={'Authorization': 'Bearer ' + token, 'X-Station-Request': '1'})
            with urlopen(check, timeout=5) as response:
                result = json.load(response)
            expected = 'skipped' if configured else 'completed'
            assert result == {'setup': expected, 'tutorial': expected}, result
        finally:
            context.close()
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which('google-chrome') or shutil.which('chromium'))
    try:
        run_profile(browser, configured=False)
        run_profile(browser, configured=True)
    finally:
        browser.close()
print('Onboarding: authentication, first run, skip, save, guide, restart, upgrade and zero TX passed')
