#!/usr/bin/env python3
"""Builds index.html from template.html and tree.js.

tree.js comes from the trainer itself (main branch), on Windows:
    cargo run --example dump_tree > tree.js
in "CptnTrainer-src/Trainer src/CptnTrainer-menu", then:
    python build.py

Lists built from private game data come out empty; their rows are kept
from the previous index.html.
"""
import json
import pathlib
import re

here = pathlib.Path(__file__).resolve().parent


def read(name):
    return (here / name).read_text(encoding="utf-8-sig")


def pages_of(text):
    start = text.index("const PAGES = [") + len("const PAGES = ")
    end = text.index("\n];", start) + 2
    return json.loads(re.sub(r",(\s*\])$", r"\1", text[start:end]))


old = read("index.html")
new = pages_of(read("tree.js"))
kept = {}
for page in pages_of(old):
    if page["items"]:
        kept.setdefault(page["title"], page["items"])

for number, page in enumerate(new):
    if not page["items"]:
        page["items"] = kept.get(page["title"]) or [
            {"id": f"preview.none.{number}", "label": "Not in this preview",
             "help": "This list is filled from game data inside the trainer.",
             "kind": {"t": "action"}}
        ]

rows = ",\n".join(
    "  " + json.dumps(page, ensure_ascii=False, separators=(",", ":")) for page in new
).replace("</", "<\\/")
banners = re.search(r"^const BANNERS = .*$", old, re.M).group(0)
html = read("template.html")
html = html.replace("/*__BANNER1__*/\n/*__BANNER2__*/\n", "")
html = html.replace("/*__PAGES__*/", "const PAGES = [\n" + rows + "\n];")
html = re.sub(r"^const BANNERS = .*$", lambda _: banners, html, flags=re.M)
(here / "index.html").write_text(html, encoding="utf-8", newline="\n")
print(len(new), "pages,", sum(len(p["items"]) for p in new), "items")
