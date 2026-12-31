"""Collects the licences of everything dibs is built from, which has to come with
every copy. Writes target/THIRD-PARTY.txt.   python scripts/licences.py <target triple>"""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NAMES = ("license", "licence", "copying", "notice", "copyright", "ofl", "unlicense")

meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", sys.argv[1]], cwd=ROOT))
used = {n["id"]: n for n in meta["resolve"]["nodes"]}

# Follow only what ends up in the programs: no build or test tools.
seen, todo = set(), [p["id"] for p in meta["packages"] if p["name"] in ("dibs-app", "dibs-cli")]
while todo:
    at = todo.pop()
    if at not in seen:
        seen.add(at)
        todo += [d["pkg"] for d in used[at]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]

texts, bare = {}, []
for p in sorted((p for p in meta["packages"] if p["id"] in seen and p["source"]), key=lambda p: p["name"]):
    name = f"{p['name']} {p['version']} ({p['license'] or 'see its files'})"
    folder = pathlib.Path(p["manifest_path"]).parent
    files = sorted(f for f in folder.rglob("*") if f.is_file() and f.name.lower().startswith(NAMES) and f.suffix.lower() in ("", ".txt", ".md", ".mit", ".apache"))
    if not files:
        bare.append(f"{name}  {p['repository'] or ''}")
    for f in files:
        texts.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), set()).add(name)

out = ["dibs is built from these open source packages. Thank you to everyone who made them."]
for text, names in sorted(texts.items(), key=lambda t: sorted(t[1])[0]):
    out.append("=" * 78 + "\n" + "\n".join(sorted(names)) + "\n" + "-" * 78 + "\n" + text)
if bare:
    out.append("=" * 78 + "\nThese name their licence but bring no text of it along:\n" + "\n".join(bare))
file = ROOT / "target" / "THIRD-PARTY.txt"
file.parent.mkdir(exist_ok=True)
file.write_text("\n\n".join(out) + "\n", encoding="utf-8")
print(f"{len(seen)} packages, {len(texts)} texts, {len(bare)} without one -> {file}")
