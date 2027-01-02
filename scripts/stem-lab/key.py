"""Key detection against hand-checked keys (GiantSteps+), on mixes and on stems.

Needs the stems of the clips from the `separate` example of mesh-cue and the
output of its `key_probe` example (Mesh's own detection), both in
~/.cache/mesh-stem-lab/giantsteps.
"""
import json
import re
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import soundfile as sf

from common import CACHE
from fit import MAJOR

GS = CACHE / "giantsteps"
NAMES = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"]
SETS = {"mix": (0, 1, 2, 3), "no drums": (0, 2, 3), "bass+other": (2, 3), "other": (3,), "bass": (2,)}


def truth():
    """Clips with one key, also modal ones (A minor phrygian counts as A minor): {name: (root, minor)}."""
    out = {}
    for f in (GS / "plus/annotations/new_annotations").glob("*.json"):
        a = json.loads(f.read_text())
        m = re.fullmatch(r"([A-G][#b]?) (major|minor)( \w+)?", a["key"][0].strip()) if len(a["key"]) == 1 else None
        if m:
            out[a["id"]] = (MAJOR[m[1]], m[2] == "minor")
    return out


def parse(k):
    return (MAJOR[k[:-1]], True) if k.endswith("m") else (MAJOR[k], False)


def verdict(got, want):
    d, (gm, wm) = (got[0] - want[0]) % 12, (got[1], want[1])
    if gm == wm:
        return {0: "exact", 5: "fifth", 7: "fifth"}.get(d, "other")
    if d == 0:
        return "parallel"
    return "relative" if (wm and d == 3) or (not wm and d == 9) else "other"


WEIGHT = {"exact": 1, "fifth": .5, "relative": .3, "parallel": .2, "other": 0}


def probe(name):
    """24 probabilities of Keysh for every set of stems."""
    import keysh
    global _net
    if "_net" not in globals():
        _net = keysh.Keysh()
    x, sr = sf.read(GS / "stems" / f"{name}.wav", dtype="float32", always_2d=True)
    x = x.reshape(len(x), 4, 2).mean(2)
    n = 30 * sr
    at = np.linspace(0, max(0, len(x) - n), 4).astype(int)
    return name, {k: np.asarray(_net.from_excerpts([x[a: a + n, s].sum(1) for a in at], sr, tuning=False)["song"],
                                float).tolist() for k, s in SETS.items()}


def report(title, got, want, genre=None):
    names = [n for n in want if n in got and (genre is None or GENRE.get(n) in genre)]
    c = Counter(verdict(got[n], want[n]) for n in names)
    n = len(names)
    score = sum(WEIGHT[k] * v for k, v in c.items()) / n
    print(f"{title:34} n {n:3}  exact {c['exact'] / n:.0%}  fifth {c['fifth'] / n:.0%}  relative {c['relative'] / n:.0%}"
          f"  parallel {c['parallel'] / n:.0%}  other {c['other'] / n:.0%}  score {100 * score:.1f}")


GENRE = {}


def best(p):
    i = int(np.argmax(p))
    return i % 12, i >= 12


def main(argv):
    want = truth()
    for line in open(GS / "genres.txt"):
        n, g = line.split()[:2]
        GENRE[n.split(".")[0]] = g
    names = [f.stem for f in sorted((GS / "stems").glob("*.wav"))]
    with ProcessPoolExecutor(8) as ex:
        probs = {n.split(".")[0]: p for n, p in ex.map(probe, names)}
    json.dump(probs, open(GS / "keysh.json", "w"))
    mesh = {k: {} for k in SETS}
    for line in open(GS / "mesh_keys.tsv"):
        n, *keys = line.rstrip("\n").split("\t")
        for k, v in zip(SETS, keys):
            if v != "?":
                mesh[k][n.split(".")[0]] = parse(v)
    want = {n: k for n, k in want.items() if n in probs}
    bass_music = {"drum-and-bass", "dubstep", "breaks", "glitch-hop"}
    for title, genre in (("all clips", None), ("drum and bass, dubstep, breaks", bass_music),
                         ("drum and bass", {"drum-and-bass"})):
        print(f"\n{title}")
        for k in SETS:
            report(f"Mesh today, {k}", mesh[k], want, genre)
        for k in SETS:
            report(f"Keysh, {k}", {n: best(p[k]) for n, p in probs.items()}, want, genre)
        for combo in (("mix", "no drums"), ("mix", "bass+other"), ("mix", "no drums", "bass+other"),
                      ("mix", "no drums", "bass+other", "other", "bass")):
            report("Keysh, mean of " + "/".join(combo) if len(combo) < 5 else "Keysh, mean of all five",
                   {n: best(np.mean([p[k] for k in combo], 0)) for n, p in probs.items()}, want, genre)
    # How much can the confidence be trusted?
    print("\nKeysh, mix + no drums + bass+other, by confidence")
    mean = {n: np.mean([p[k] for k in ("mix", "no drums", "bass+other")], 0) for n, p in probs.items() if n in want}
    for lo, hi in ((0, .4), (.4, .6), (.6, .8), (.8, 1.01)):
        part = {n: want[n] for n, p in mean.items() if lo <= p.max() < hi}
        if part:
            report(f"  {lo:.1f} to {min(hi, 1):.1f}", {n: best(mean[n]) for n in part}, part)
