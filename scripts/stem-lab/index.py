"""Prepares the library for the stem search: levels per bar and COCOLA vectors."""
import os
import subprocess
from concurrent.futures import ProcessPoolExecutor

import numpy as np

from common import CACHE, SR, library
from fit import DROP, SONG, Cocola, song_tempo, window

INDEX = CACHE / "index"
# DROP: single stems and the mix without one stem, at the drop.
# SONG: the part with the most singing.
AT = (0, 8)


def one(t):
    target = INDEX / f"{t['id']}.npz"
    if target.exists():
        return None
    try:
        # ffmpeg decodes the long 8-channel files much faster than libsndfile
        raw = subprocess.run(["ffmpeg", "-v", "error", "-threads", "1", "-i", t["path"], "-f", "f32le", "-"],
                             capture_output=True, check=True).stdout
        x = np.frombuffer(raw, np.float32)
        x = x.reshape(-1, 4, 2).transpose(1, 0, 2)
        bar, tempo = t["bar"], song_tempo(t["bpm"])
        if tempo != t["bpm"]:
            bar /= 2
        # Bars counted from the drop, the first one is bar `first`
        first = -int(t["drop"] // bar)
        last = int((x.shape[1] - t["drop"]) // bar)
        pos = lambda b: int(round(t["drop"] + b * bar))
        level = np.array([[np.sqrt(np.mean(x[s, pos(b): pos(b + 1)] ** 2) + 1e-12) for b in range(first, last)]
                          for s in range(4)])
        # 16 bars with the most singing, in steps of 8 bars from the drop
        starts = [b for b in range(-(-first // 8) * 8, last - 16, 8)]
        song = max(starts, key=lambda b: np.sort(level[0, b - first: b - first + 16])[4:].mean()) if starts else 0
        d = x[:, pos(0): pos(0) + int(13 * bar)]
        full = d.sum(0)
        sig = dict(zip(DROP, [*d, *[full - d[s] for s in range(4)]]))
        feats = [window(sig[k], bar, a, tempo) for k in DROP for a in AT]
        v = x[:, pos(song): pos(song) + int(13 * bar)]
        sig = {"vocals": v[0], "other": v[3], "song": v[0] + v[3]}
        feats += [window(sig[k], bar, a, tempo) for k in SONG for a in AT]
        np.savez(target, feats=np.stack(feats), level=level, first=first, song=song)
    except Exception as e:
        return f"{t['id']}: {e}"


def embed(track_id):
    """One thread per process: the small network gains nothing from more."""
    global _model
    if "_model" not in globals():
        import torch
        torch.set_num_threads(1)
        _model = Cocola()
    return _model.embed(np.load(INDEX / f"{track_id}.npz")["feats"].astype(np.float32))


def main(argv):
    INDEX.mkdir(parents=True, exist_ok=True)
    tracks = library()
    with ProcessPoolExecutor(int(argv[0]) if argv else os.cpu_count() // 2) as ex:
        for r in ex.map(one, tracks, chunksize=4):
            if r:
                print(r)
        done = [t["id"] for t in tracks if (INDEX / f"{t['id']}.npz").exists()]
        vecs = list(ex.map(embed, done, chunksize=8))
    np.savez(CACHE / "vectors.npz", ids=np.array(done), vecs=np.stack(vecs))
    print(len(done), "tracks")
