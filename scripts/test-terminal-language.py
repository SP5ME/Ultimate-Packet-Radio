# SPDX-License-Identifier: GPL-3.0-only
"""Run with Playwright and Chromium after building the Terminal radio_host example."""
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import tempfile

from playwright.sync_api import expect, sync_playwright


root = Path(__file__).resolve().parents[1]
host = root / "target/debug/examples/radio_host"
token = secrets.token_hex(32)
bridge = (root / "apps/desktop/src/bridge.js").read_text(encoding="utf-8")
with tempfile.TemporaryDirectory() as work, sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page()
    page.set_default_timeout(5000)
    errors = []
    page.on("pageerror", lambda error: errors.append(error))
    proc = subprocess.Popen(
        [str(host)], cwd=work, stdout=subprocess.PIPE, text=True,
        env={**os.environ, "STATION_TOKEN": token},
    )
    try:
        url = proc.stdout.readline().strip().split()[-1]
        page.add_init_script(script=bridge.replace(
            "__UPR_ORIGIN__", json.dumps(url)
        ).replace("__UPR_BEARER__", json.dumps(token)))
        # A filename that also occurs as a translated column heading.
        page.route("**/api/files", lambda route: route.fulfill(json={
            "files": [{"name": "Nazwa", "size": 123, "modified": 100}],
            "count": 1, "maxFiles": 10, "usedBytes": 123,
        }))
        page.route("**/api/desktop/autostart", lambda route: route.fulfill(json={"enabled": False, "available": True}))
        page.goto(url)
        page.wait_for_selector("#server-light.online")
        page.evaluate("showView('files')")
        expect(page.locator(".file-info strong")).to_have_text("Nazwa")
        page.evaluate("showView('monitor')")
        page.locator("#monitor-view-freeze").click()
        page.evaluate("renderMonitorView({monitor:[]})")
        for lang in ["pl", "en"] * 2:
            page.evaluate("lang=>loadLanguage(lang)", lang)
            en = lang == "en"
            assert page.evaluate("translateSessionStatus('Session with PEER-1 already exists')") == (
                "Session with PEER-1 already exists" if en else "Sesja z PEER-1 już istnieje")
            assert page.evaluate("translateSessionStatus('Link restored after reset: PEER-1')") == (
                "Link restored after reset: PEER-1" if en else "Po resecie przywrócono połączenie z PEER-1")
            hints = (["Destination, e.g. CQ", "Digipeater path (optional)",
                      "Enter a broadcast message…"] if en else
                     ["Cel, np. CQ", "Ścieżka digi, opcjonalnie", "Wpisz wiadomość broadcast…"])
            for field, hint in zip(("destination", "via", "text"), hints):
                expect(page.locator("#monitor-broadcast-" + field)).to_have_attribute("placeholder", hint)
            expect(page.locator("#monitor-view-freeze")).to_have_text(
                "Resume view" if en else "Wznów widok")
            expect(page.locator("#monitor-view-export")).to_have_text(
                "Export ↓" if en else "Eksport ↓")
            expect(page.locator("#monitor-view-body")).to_contain_text(
                "No frames" if en else "Brak ramek")
            expect(page.locator("#files-view-grid")).to_have_text("Grid" if en else "Kafelki")
            expect(page.locator(".file-actions button")).to_have_text(
                ["Preview", "Download ↓", "Delete"] if en else ["Podgląd", "Pobierz ↓", "Usuń"])
            expect(page.locator(".file-info strong")).to_have_text("Nazwa")
        page.evaluate("renderMonitorView({monitor:[{kind:'rx',text:'Rozmiar'}]})")
        page.evaluate("translateDom()")
        expect(page.locator("#monitor-view-body")).to_have_text("Rozmiar")
        # Stub the endpoint so a regression test can never send a radio frame.
        page.route("**/api/broadcast", lambda route: route.fulfill(
            status=400, json={"error": "TNC interface is offline"}))
        page.locator("#monitor-broadcast-text").fill("Test")
        page.evaluate("""() => {
            renderBroadcastInterfaces([{id:0, name:'Test', online:true}]);
            document.getElementById('monitor-broadcast-form').requestSubmit();
        }""")
        expect(page.locator("#error")).to_have_text("TNC interface is offline")
        page.route("**/api/broadcast", lambda route: route.fulfill(json={}))
        page.evaluate("""() => {
            renderBroadcastInterfaces([{id:0, name:'Test', online:true}]);
            document.getElementById('monitor-broadcast-form').requestSubmit();
        }""")
        expect(page.locator("#toast")).to_have_text("Broadcast accepted for transmission.")
        page.evaluate("""() => {
            window.showSaveFilePicker = async options => {
                window.exportType = options.types[0].description;
                throw new DOMException('Cancel', 'AbortError');
            };
        }""")
        page.locator("#monitor-view-export").click()
        assert page.evaluate("window.exportType") == "Text file"
        page.evaluate("""() => {
            showView('terminal');
            const snapshot = structuredClone(state.snapshot);
            const session = snapshot.sessions[0];
            const update = (status, incoming=false) => {
                Object.assign(session, {state:status, incoming, call:'TEST-2'});
                render(snapshot);
            };
            const input = document.getElementById('message');
            const other = document.getElementById('connect-open');
            const check = expected => {
                if(document.activeElement !== expected) throw Error('Unexpected focus: '+document.activeElement.id);
            };
            selectOutgoingSession(0);
            other.focus();
            update('Negotiating');
            update('Connecting');
            check(other);
            update('Connected');
            check(input);
            other.focus();
            update('Connected');
            check(other);
            update('Idle');
            update('Connected', true);
            check(other);
            update('Idle');
            selectOutgoingSession(0);
            update('Connecting');
            update('Connected', true);
            check(other);
        }""")
        page.evaluate("showView('settings')")
        page.wait_for_selector("#settings-tabs")
        page.evaluate("loadLanguage('en')")
        save = page.locator("#config-save")
        expect(save).to_be_enabled()
        name = page.locator("#settings-myname")
        station_tab = page.evaluate("settingsTabItems().findIndex(item=>item.key==='settings.station')")
        assert station_tab >= 0
        page.evaluate("i=>selectSettingsTab(i)", station_tab)
        expect(page.locator("#settings-language")).to_be_hidden()
        application_tab = page.locator("#settings-tabs").get_by_role("button", name="Application", exact=True)
        application_tab.click()
        expect(page.locator("#settings-language")).to_be_visible()
        expect(page.locator("#settings-updates")).to_be_visible()
        page.locator("#settings-tabs").get_by_role("button", name="Notifications", exact=True).click()
        expect(page.locator('[data-settings-key="notifications"] .notification-settings')).to_have_count(1)
        page.evaluate("i=>selectSettingsTab(i)", station_tab)
        previous_name = name.input_value()
        name.fill("Settings test")
        expect(page.locator(".settings-footer [role=status]")).to_have_text("Unsaved changes")
        page.evaluate("i=>{selectSettingsTab(i===0?1:0); selectSettingsTab(i)}", station_tab)
        expect(name).to_have_value("Settings test")
        page.evaluate("showView('terminal')")
        page.get_by_role("button", name="Keep editing").click()
        expect(name).to_have_value("Settings test")
        page.evaluate("showView('terminal')")
        page.keyboard.press("Escape")
        expect(page.locator("#view-settings")).to_be_visible()
        page.evaluate("showView('terminal')")
        page.get_by_role("button", name="Discard changes").click()
        expect(page.locator("#view-terminal")).to_be_visible()
        page.evaluate("showView('settings')")
        expect(save).to_be_enabled()
        expect(name).to_have_value(previous_name)
        page.evaluate("i=>selectSettingsTab(i)", station_tab)
        name.fill("Settings saved")
        page.evaluate("showView('terminal')")
        page.get_by_role("button", name="Save changes", exact=True).last.click()
        expect(page.locator("#view-terminal")).to_be_visible(timeout=5000)
        page.evaluate("showView('settings')")
        expect(save).to_be_enabled()
        expect(name).to_have_value("Settings saved")
        alert = page.locator("#error")
        invalid = "error(Error('Call must be 1-6 letters/digits with optional SSID 0-15'))"
        page.evaluate(invalid)
        expect(alert).to_be_visible()
        expect(alert).to_have_css("position", "fixed")
        expect(alert).to_have_css("border-top-style", "solid")
        page.set_viewport_size({"width": 390, "height": 520})
        expect(save).to_be_in_viewport()
        page.wait_for_timeout(5500)
        page.evaluate("window.scrollTo(0, document.body.scrollHeight)")
        expect(alert).to_be_in_viewport(ratio=0.99)
        assert alert.bounding_box()["y"] < 40
        expect(alert).to_be_hidden(timeout=5500)
        page.evaluate(invalid)
        page.evaluate("window.scrollTo(0, document.body.scrollHeight)")
        alert.get_by_role("button", name="Dismiss error").click(timeout=2000)
        expect(alert).to_be_hidden(timeout=500)
        page.evaluate(invalid)
        expect(alert).to_be_visible()
        page.evaluate("selectSettingsTab(1)")
        expect(alert).to_be_hidden(timeout=500)
        page.evaluate(invalid)
        expect(alert).to_be_visible()
        page.evaluate("showView('terminal')")
        expect(alert).to_be_hidden(timeout=500)
        # The same validation error also occurs outside Settings and inside Connect.
        page.evaluate("loadLanguage('pl')")
        page.evaluate(invalid)
        expect(alert).to_contain_text("Znak musi mieć")
        expect(alert).to_have_css("position", "fixed")
        page.evaluate("showView('monitor')")
        expect(alert).to_be_hidden()
        page.evaluate("showView('terminal'); openConnect()")
        page.evaluate(invalid)
        expect(page.locator("dialog:modal #error")).to_be_visible()
        alert.get_by_role("button", name="Zamknij komunikat").click()
        expect(alert).to_be_hidden()
        page.evaluate("document.querySelector('dialog:modal').close()")
        page.clock.install()
        page.evaluate(invalid)
        page.clock.fast_forward(9900)
        expect(alert).to_be_visible()
        page.clock.fast_forward(200)
        expect(alert).to_be_hidden()
        # Session text must keep updating while the separate web/details request is pending.
        page.reload()
        page.wait_for_selector("#server-light.online")
        page.evaluate("showView('terminal')")
        snapshot = page.evaluate("request('state', {method:'GET'})")
        snapshot["sessions"][0].update(state="Connected", call="REMOTE")
        page.route("**/api/state", lambda route: route.fulfill(json=snapshot))
        page.wait_for_function("() => state.snapshot?.sessions[0].state === 'Connected'")
        held_details = []
        with page.expect_request("**/api/web/details"):
            page.route("**/api/web/details", lambda route: held_details.append(route))
        snapshot["sessions"][0]["history"].append(
            {"id": 1, "kind": "rx", "text": "Session RX while web details are pending"}
        )
        expect(page.locator("#history .rx")).to_have_text(
            snapshot["sessions"][0]["history"][0]["text"], timeout=1100
        )
        assert held_details
        page.unroute("**/api/web/details")
        for route in held_details:
            route.continue_()
        assert not errors, errors
    finally:
        proc.terminate()
        proc.wait(timeout=10)
        browser.close()
