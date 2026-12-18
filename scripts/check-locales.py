# SPDX-License-Identifier: GPL-3.0-only
"""Validate the shared UPR UI catalogue and literal key references."""
import json
from pathlib import Path
import re
from string import Formatter

UI = Path(__file__).resolve().parents[1] / "crates/upr-runtime/web/lang"


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate key: {key}")
        if not re.fullmatch(r"[a-z][a-zA-Z0-9_.]*", key):
            raise ValueError(f"invalid key: {key}")
        if not isinstance(value, str) or not value.strip():
            raise ValueError(f"empty or invalid value: {key}")
        result[key] = value
    return result


def parameters(path):
    try:
        entries = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique)
        if not isinstance(entries, dict):
            raise ValueError("expected an object")
        result = {}
        for key, text in entries.items():
            fields = []
            for _, name, spec, conv in Formatter().parse(text):
                if name is not None:
                    if spec or conv or not name.isidentifier():
                        raise ValueError(f"invalid placeholder: {key}")
                    fields.append(name)
            result[key] = sorted(fields)
        return result
    except ValueError as exc:
        raise SystemExit(f"{path}: {exc}") from exc


base = parameters(UI / "en.json")
languages = set()
for file in UI.glob("*.json"):
    languages.add(file.stem)
    translated = parameters(file)
    for key in sorted(base.keys() | translated.keys()):
        if base.get(key) != translated.get(key):
            raise SystemExit(f"{file}: missing/extra key or different placeholders: {key}")
if not {"en", "pl"} <= languages:
    raise SystemExit("English and Polish required")
for file in [*UI.parent.glob("*.html"), *UI.parent.glob("*.js")]:
    for key in re.findall(r"""(?:data-i18n=|data-upr-text=|\bt\()["']([^"']+)["']""", file.read_text(encoding="utf-8")):
        if key not in base:
            raise SystemExit(f"{file}: missing translation: {key}")
# Notification rows include both HTML and dynamically inserted events.
html = (UI.parent / "index.html").read_text(encoding="utf-8")
events = set(re.findall(r'data-notification-kind="([a-z_]+)"', html))
events.update({"tnc_connected", "tnc_disconnected", "mheard_new_station"})
required = {"event." + event for event in events} | {f"sound.{i}" for i in range(4)}
required.update({"composer.enter", "files.empty"})
if missing := required - base.keys():
    raise SystemExit(f"Missing UI translations: {sorted(missing)}")
print(f"UI: {len(base)} keys, {sorted(languages)}")
