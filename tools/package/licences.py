"""Prints the licences of all Rust packages that are part of dh2-hunt: python licences.py"""

import collections
import json
import pathlib
import subprocess
import sys

TARGET = "x86_64-pc-windows-msvc"
run = lambda *a: subprocess.run(["cargo", *a], capture_output=True, check=True, encoding="utf8").stdout
used = {tuple(l.split()[:2]) for l in run("tree", "-p", "dh2-hunt", "-e", "normal", "--target", TARGET, "--prefix", "none").splitlines() if l}
packages = [p for p in json.loads(run("metadata", "--format-version", "1", "--filter-platform", TARGET))["packages"] if (p["name"], "v" + p["version"]) in used and p["source"]]

texts, bare = collections.defaultdict(list), []
for p in packages:
    folder = pathlib.Path(p["manifest_path"]).parent
    files = sorted(f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE")))
    # Of a choice of licences, the shorter MIT text is enough.
    mit = [f for f in files if "MIT" in f.name.upper()]
    if "MIT" in p["license"] and " AND " not in p["license"] and mit:
        files = mit
    name = f"{p['name']} {p['version']} ({p['license']})"
    for f in files:
        texts[f.read_text(encoding="utf8", errors="replace").replace("\r\n", "\n").strip()].append(name)
    if not files:
        bare.append(name + (", by " + ", ".join(a.split(" <")[0] for a in p["authors"]) if p["authors"] else "") + (f", {p['repository']}" if p["repository"] else ""))

sys.stdout.reconfigure(encoding="utf8")
line = "\n\n" + "-" * 78 + "\n"
print("The program is written in Rust and contains the Rust standard library (MIT or Apache 2.0,\nhttps://www.rust-lang.org) and the packages below, under their licences.")
if bare:
    print(line + "Packages without a licence text of their own. The usual texts of these licences apply,\nsee https://spdx.org/licenses/\n\n" + "\n".join(bare))
for text, names in sorted(texts.items(), key=lambda t: t[1][0].lower()):
    print(line + "\n".join(names) + "\n\n" + text)
