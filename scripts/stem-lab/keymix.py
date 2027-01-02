"""The key model of `keymodel`, trained on the whole mixes of all labelled clips.

Needs no separation, so it can use more clips. Three registers take the place
of the stems.
"""
import subprocess
from concurrent.futures import ProcessPoolExecutor

import numpy as np

from key import GS, GENRE, best, report, truth
from keymodel import predict, train, turned

RANGES = ((24, 48), (48, 72), (72, 96))


def notes(name):
    import librosa
    r = subprocess.run(["ffmpeg", "-v", "error", "-i", next((GS / "audio").glob(f"{name}.*")), "-ac", "1", "-ar",
                        "11025", "-f", "f32le", "-"], capture_output=True, check=True).stdout
    y = librosa.effects.harmonic(np.frombuffer(r, np.float32), margin=2)
    tune = librosa.estimate_tuning(y=y, sr=11025)
    c = np.abs(librosa.cqt(y, sr=11025, hop_length=1024, fmin=librosa.midi_to_hz(24), n_bins=72 * 3,
                           bins_per_octave=36, tuning=tune))
    c = np.maximum(np.maximum(np.roll(c, 1, 0), c), np.roll(c, -1, 0))[::3]
    out = []
    for lo, hi in RANGES:
        pc = c[lo - 24: hi - 24].reshape(-1, 12, c.shape[1]).sum(0)
        level = pc.sum(0)
        on = level > 0.1 * np.percentile(level, 95)
        out.append([(pc[:, on] / level[on]).mean(1), np.bincount(pc[:, on].argmax(0), minlength=12) / on.sum()])
    return name, np.array(out)


def main(argv):
    want = truth()
    for line in open(GS / "genres.txt"):
        n, g = line.split()[:2]
        GENRE[n.split(".")[0]] = g
    have = {f.name.split(".")[0]: f.name.rsplit(".", 1)[0] for f in (GS / "audio").glob("*.mp3")}
    ids = sorted(n for n in want if n in have)
    with ProcessPoolExecutor(10) as ex:
        x = dict(ex.map(notes, [have[i] for i in ids]))
    feats = np.stack([x[have[i]] for i in ids])
    y = np.array([want[i][0] + 12 * want[i][1] for i in ids])
    fold = np.random.default_rng(0).permutation(len(ids)) % 10
    f = turned(np.log(feats.reshape(len(ids), -1, 12) + 0.01))
    f -= f.mean((0, 1))
    for l2 in (.02, .08, .3):
        p = np.zeros((len(ids), 24))
        for k in range(10):
            p[fold == k] = predict(f[fold == k], train(f[fold != k], y[fold != k], l2))
        got = {i: best(q) for i, q in zip(ids, p)}
        sub = {i: want[i] for i in ids}
        report(f"own model, l2 {l2}", got, sub)
        report("  drum and bass, dubstep, breaks", got, sub, {"drum-and-bass", "dubstep", "breaks", "glitch-hop"})
        top = p.max(1)
        for lo, hi in ((0, .5), (.5, .8), (.8, .95), (.95, 1.01)):
            part = {i: want[i] for i, t in zip(ids, top) if lo <= t < hi}
            if part:
                report(f"  sure {lo} to {min(hi, 1)}", got, part)
