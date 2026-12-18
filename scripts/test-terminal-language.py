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
        assert not errors, errors
    finally:
        proc.terminate()
        proc.wait(timeout=10)
        browser.close()
