"""A small key model of our own that uses the stems.

Every stem gives the share of each of the 12 notes. The model has one weight
per note (counted from the root), stem and mode, the same for all 12 roots. So
it has few weights, trains in seconds on public labels and runs anywhere.
Tested with 10-fold cross-validation: no clip is judged by a model that saw it.
"""
import json
from concurrent.futures import ProcessPoolExecutor

import numpy as np
import soundfile as sf

from key import GENRE, GS, best, report, truth

# Name: stems, lowest and highest note (MIDI)
PARTS = {"bass": ((2,), 24, 60), "other low": ((3,), 36, 60), "other high": ((3,), 60, 96),
         "vocals": ((0,), 48, 84), "no drums": ((0, 2, 3), 24, 96)}


def notes(name):
    """[parts, 2, 12]: share of each note by loudness, and by how often it is the strongest one."""
    import librosa
    x, sr = sf.read(GS / "stems" / f"{name}.wav", dtype="float32", always_2d=True)
    x = x.reshape(len(x), 4, 2).mean(2)
    out = []
    cache = {}
    for stems, lo, hi in PARTS.values():
        if stems not in cache:
            y = librosa.resample(x[:, stems].sum(1), orig_sr=sr, target_sr=11025)
            tune = librosa.estimate_tuning(y=y, sr=11025) if np.abs(y).max() > 1e-3 else 0.0
            c = np.abs(librosa.cqt(y, sr=11025, hop_length=1024, fmin=librosa.midi_to_hz(24), n_bins=72 * 3,
                                   bins_per_octave=36, tuning=tune))
            # Three bins per note, the middle one on pitch
            c = np.maximum(np.maximum(np.roll(c, 1, 0), c), np.roll(c, -1, 0))[::3]
            cache[stems] = c
        c = cache[stems][lo - 24: hi - 24]
        pc = np.zeros((12, c.shape[1]))
        for k in range(len(c)):
            pc[(lo + k) % 12] += c[k]
        level = pc.sum(0)
        on = level > 0.1 * np.percentile(level, 95) + 1e-4
        if not on.any():
            out.append(np.full((2, 12), 1 / 12))
            continue
        share = (pc[:, on] / level[on]).mean(1)
        top = np.bincount(pc[:, on].argmax(0), minlength=12) / on.sum()
        out.append(np.stack([share, top]))
    return name, np.stack(out)


def turned(x):
    """[n, features, 12] -> [n, 12 roots, features * 12]: the notes counted from every root."""
    return np.stack([np.roll(x, -r, axis=2).reshape(len(x), -1) for r in range(12)], 1)


def train(x, y, l2=0.02, steps=400):
    """`x` from `turned`, `y` = root + 12 * minor. Returns weights [2, features * 12] and two offsets."""
    import torch
    x, y = torch.tensor(x, dtype=torch.float32), torch.tensor(y)
    w, b = torch.zeros(2, x.shape[2], requires_grad=True), torch.zeros(2, requires_grad=True)
    opt = torch.optim.LBFGS([w, b], max_iter=steps, line_search_fn="strong_wolfe")

    def loss():
        opt.zero_grad()
        out = torch.cat([x @ w[0] + b[0], x @ w[1] + b[1]], 1)
        v = torch.nn.functional.cross_entropy(out, y) + l2 * (w ** 2).sum() / 10
        v.backward()
        return v

    opt.step(loss)
    return w.detach().numpy(), b.detach().numpy()


def predict(x, model):
    w, b = model
    z = np.concatenate([x @ w[0] + b[0], x @ w[1] + b[1]], 1)
    z = np.exp(z - z.max(1, keepdims=True))
    return z / z.sum(1, keepdims=True)


def main(argv):
    want = truth()
    for line in open(GS / "genres.txt"):
        n, g = line.split()[:2]
        GENRE[n.split(".")[0]] = g
    names = sorted(f.stem for f in (GS / "stems").glob("*.wav") if f.stem.split(".")[0] in want)
    with ProcessPoolExecutor(8) as ex:
        x = dict(ex.map(notes, names))
    names = [n for n in names if np.isfinite(x[n]).all()]
    ids = [n.split(".")[0] for n in names]
    y = np.array([want[i][0] + 12 * want[i][1] for i in ids])
    feats = np.stack([x[n] for n in names])                       # [n, parts, 2, 12]
    fold = np.random.default_rng(0).permutation(len(names)) % 10
    keysh = json.load(open(GS / "keysh.json")) if (GS / "keysh.json").exists() else {}
    sub = {i: want[i] for i in ids}
    print(f"{len(ids)} clips")

    def test(title, parts, l2=0.02):
        f = turned(np.log(feats[:, parts].reshape(len(names), -1, 12) + 0.01))
        f -= f.mean((0, 1))
        p = np.zeros((len(names), 24))
        for k in range(10):
            p[fold == k] = predict(f[fold == k], train(f[fold != k], y[fold != k], l2))
        report(title, {i: best(q) for i, q in zip(ids, p)}, sub)
        return p

    test("own model, whole mix only", [4])
    for l2 in (.005, .02, .08, .3):
        p = test(f"own model, all stems, l2 {l2}", [0, 1, 2, 3, 4], l2)
    if keysh:
        report("Keysh, mix", {i: best(keysh[i]["mix"]) for i in ids}, sub)
    return p
