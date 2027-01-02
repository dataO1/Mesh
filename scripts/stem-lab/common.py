"""Reading Mesh's tracks: 8-channel FLAC with the stems vocals, drums, bass, other."""
import csv
import json
import os
import subprocess
from pathlib import Path

import numpy as np
import soundfile as sf

SR = 48000
STEMS = ("vocals", "drums", "bass", "other")
CACHE = Path(os.environ.get("MESH_STEM_LAB", Path.home() / ".cache/mesh-stem-lab"))
MODELS = CACHE / "models"


def library():
    """Tracks with tempo, key and drop, from the two files that
    `export_analysis` (mesh-core) and `dump_track_list` (mesh-cue) write."""
    tracks = json.load(open(CACHE / "analysis.json"))["tracks"]
    with open(CACHE / "tracks.csv") as f:
        rows = {r["path"]: r for r in csv.DictReader(f) if r["drop_marker"]}
    drops = {k: int(r["drop_marker"]) for k, r in rows.items()}
    out = []
    for t in tracks:
        if t.get("bpm") and t.get("key") and t["path"] in drops and os.path.exists(t["path"]):
            t["drop"] = drops[t["path"]]
            t["track_id"] = int(rows[t["path"]]["track_id"])
            t["bar"] = 240.0 / t["bpm"] * SR
            t["id"] = Path(t["path"]).stem
            out.append(t)
    return out


def find(tracks, text):
    hit = [t for t in tracks if text.lower() in t["id"].lower()]
    if not hit:
        raise SystemExit(f"No track with a drop matches '{text}'")
    return min(hit, key=lambda t: len(t["id"]))


def read(track, bars, start_bar=0):
    """Stems from `start_bar` bars after the drop, as [4, samples, 2]."""
    start = int(round(track["drop"] + start_bar * track["bar"]))
    n = int(round(bars * track["bar"]))
    skip = max(0, -start)
    x, _ = sf.read(track["path"], start=max(0, start), frames=n - skip, dtype="float32", always_2d=True)
    x = np.pad(x, ((skip, max(0, n - skip - len(x))), (0, 0)))
    return x.reshape(len(x), 4, 2).transpose(1, 0, 2)


def stretch(x, ratio=1.0, semitones=0.0):
    """Changes length (by `ratio`) and pitch of [samples, 2] with Rubber Band R3."""
    if abs(ratio - 1) < 1e-4 and abs(semitones) < 1e-3:
        return x
    import tempfile
    # Rubber Band turns the whole file down when its output clips, so leave room
    room = 4 * max(1.0, float(np.abs(x).max()))
    with tempfile.TemporaryDirectory() as d:
        sf.write(f"{d}/a.wav", x / room, SR, subtype="FLOAT")
        subprocess.run(["rubberband", "-3", "-q", "-t", str(ratio), "-p", str(semitones), f"{d}/a.wav", f"{d}/b.wav"],
                       check=True, capture_output=True)
        y, _ = sf.read(f"{d}/b.wav", dtype="float32", always_2d=True)
    y = y * room
    n = int(round(len(x) * ratio))
    return np.pad(y, ((0, max(0, n - len(y))), (0, 0)))[:n]


def rms(x):
    return float(np.sqrt(np.mean(np.square(x)) + 1e-12))


def loud_rms(x):
    """Level of the loud parts, so that pauses do not count."""
    n = SR // 10
    f = np.sqrt(np.mean(np.square(x[: len(x) // n * n].reshape(-1, n * x.shape[1])), 1) + 1e-12)
    return float(np.percentile(f, 80))
