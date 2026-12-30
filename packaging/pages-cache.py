#!/usr/bin/env python3
"""Adds a version to the cache that Orange Pis update from (GitHub Pages), and
takes out old versions.

    packaging/pages-cache.py <site> <new files> <version> <commit>

GitHub Pages holds 1 GB. The site keeps everything that its newest versions
need. The versions in versions.json are the ones that devices offer.
"""
import json, re, shutil, sys
from datetime import datetime, timezone
from pathlib import Path

KEEP = 3
LIMIT = 900 * 10**6

site, new, version, commit = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4]


def field(narinfo, name):
    found = re.search(rf"^{name}: (.*)$", narinfo.read_text(), re.M)
    return found.group(1) if found else ""


# versions.json has the names of GitHub's list of releases, the player reads both
manifest = site / "versions.json"
versions = json.loads(manifest.read_text())["versions"] if manifest.exists() else []
versions = [v for v in versions if v["tag_name"] != version]
versions.insert(0, {
    "tag_name": version,
    "prerelease": "-" in version,
    "commit": commit,
    "published_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
})

shutil.copytree(new, site, dirs_exist_ok=True)
contents = site / "contents"
contents.mkdir(exist_ok=True)
(contents / version).write_text("".join(sorted(f"{f.stem}\n" for f in new.glob("*.narinfo"))))

infos = {f.stem: f for f in site.glob("*.narinfo")}


def needed_by(tag):
    listed = contents / tag
    if listed.exists():
        return set(listed.read_text().split())
    # Versions before this list existed: the player and what it needs
    name = f"mesh-player-{tag.removeprefix('v')}"
    todo = [h for h, f in infos.items() if field(f, "StorePath").partition("-")[2] == name]
    found = set()
    while todo:
        h = todo.pop()
        if h in infos and h not in found:
            found.add(h)
            todo += [r.partition("-")[0] for r in field(infos[h], "References").split()]
    return found


def size(hashes):
    return sum((site / u).stat().st_size for u in {field(infos[h], "URL") for h in hashes if h in infos})


# The newest version always stays, older ones only as long as there is room
kept, keep = [], set()
for entry in versions:
    needs = needed_by(entry["tag_name"])
    if kept and (len(kept) == KEEP or size(keep | needs) > LIMIT):
        break
    kept.append(entry)
    keep |= needs

for h, f in infos.items():
    if h not in keep:
        f.unlink()
files = {field(infos[h], "URL") for h in keep if h in infos}
for f in (site / "nar").iterdir():
    if f"nar/{f.name}" not in files:
        f.unlink()
tags = {v["tag_name"] for v in kept}
for f in contents.iterdir():
    if f.name not in tags:
        f.unlink()
manifest.write_text(json.dumps({"versions": kept}, indent=2) + "\n")

missing = [h for h in keep if h not in infos or not (site / field(infos[h], "URL")).exists()]
if missing:
    sys.exit(f"missing in the cache: {missing}")
print(f"{len(keep)} packages, {size(keep) / 1e6:.0f} MB, for {', '.join(sorted(tags, reverse=True))}")
