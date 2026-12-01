"""Adds the NOTICE files of all dependencies to the third-party license page.

Apache-2.0 requires shipping a library's NOTICE file if it has one;
cargo-about only collects license texts, so this fills that gap.
Usage: python3 scripts/append_notices.py ui/third-party-licenses.html
"""

import html
import json
import pathlib
import subprocess
import sys

meta = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--manifest-path", "src-tauri/Cargo.toml"]
    )
)

notices = []
for pkg in sorted(meta["packages"], key=lambda p: (p["name"], p["version"])):
    if pkg["source"] is None:  # Trackbeam itself
        continue
    folder = pathlib.Path(pkg["manifest_path"]).parent
    for f in sorted(folder.iterdir()):
        if f.is_file() and f.name.upper().startswith("NOTICE"):
            notices.append((pkg["name"], pkg["version"], f.read_text(encoding="utf-8", errors="replace")))

if notices:
    section = "<h2>NOTICE-Dateien</h2>\n" + "\n".join(
        f'<div class="license"><h3>{html.escape(n)} {html.escape(v)}</h3><pre>{html.escape(t)}</pre></div>'
        for n, v, t in notices
    )
else:
    section = "<h2>NOTICE-Dateien</h2>\n<p>Keine der Bibliotheken enthält eine NOTICE-Datei.</p>"

page = pathlib.Path(sys.argv[1])
text = page.read_text(encoding="utf-8")
if "<!-- NOTICES -->" not in text:
    sys.exit("placeholder <!-- NOTICES --> missing")
page.write_text(text.replace("<!-- NOTICES -->", section), encoding="utf-8")
print(f"{len(notices)} NOTICE file(s):", ", ".join(f"{n} {v}" for n, v, _ in notices))
