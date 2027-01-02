"""Our own fit score: a small layer on top of COCOLA, trained on the library.

The stems of one track belong together, those of two tracks do not (the idea of
Huang et al. 2021). Artists in the test do not appear in the training, so the
model cannot win by knowing an artist's sound.
"""
import sys

import numpy as np

from common import CACHE, STEMS
from fit import Library


def groups(lib):
    """Artists that share a track get the same number."""
    parent = {}

    def root(a):
        while parent.setdefault(a, a) != a:
            a = parent[a]
        return a

    names = []
    for t in lib.tracks:
        a = [n.strip().lower() for n in (t.get("artist") or t["id"]).replace(" feat. ", ",").split(",")]
        names.append(a[0])
        for b in a[1:]:
            parent[root(b)] = root(a[0])
    return np.array([root(a) for a in names])


def train(lib, rows, size=128, epochs=60, seed=0):
    """One projection per stem. Returns {stem: (matrix, offset)}."""
    import torch
    torch.set_num_threads(2)            # small matrices, more threads only wait
    torch.manual_seed(seed)
    x = {s: torch.tensor(lib.vec(s)[rows]) for s in STEMS}                 # [n, 2, 512]
    active = {s: torch.tensor(lib.level[rows][:, i, 1] > .6) for i, s in enumerate(STEMS)}
    nets = torch.nn.ModuleDict({s: torch.nn.Sequential(torch.nn.Dropout(.3), torch.nn.Linear(512, size)) for s in STEMS})
    opt = torch.optim.AdamW(nets.parameters(), lr=1e-3, weight_decay=.05)
    f = torch.nn.functional
    for _ in range(epochs):
        for b in torch.randperm(len(rows)).split(128):
            loss = 0
            for i, p in enumerate(STEMS):
                for q in STEMS[i + 1:]:
                    k = b[active[p][b] & active[q][b]]
                    if len(k) < 8:
                        continue
                    w = torch.randint(0, 2, (1,)).item()
                    u = f.normalize(nets[p](x[p][k, w]), dim=1)
                    v = f.normalize(nets[q](x[q][k, w]), dim=1)
                    z, y = u @ v.T / .1, torch.arange(len(k))
                    loss = loss + f.cross_entropy(z, y) + f.cross_entropy(z.T, y)
            opt.zero_grad()
            loss.backward()
            opt.step()
    nets.eval()
    return {s: (nets[s][1].weight.detach().numpy(), nets[s][1].bias.detach().numpy()) for s in STEMS}


def project(model, name, x):
    w, b = model[name]
    y = x @ w.T + b
    return y / np.linalg.norm(y, axis=-1, keepdims=True)


def main(argv):
    lib = Library()
    g = groups(lib)
    fold = {a: i % 5 for i, a in enumerate(np.random.default_rng(0).permutation(np.unique(g)))}
    fold = np.array([fold[a] for a in g])
    places = {(s, k): [] for s in STEMS for k in ("COCOLA", "own")}
    for k in range(5):
        model = train(lib, np.where((fold != k) & (lib.tempo > 160))[0])
        for i, name in enumerate(STEMS):
            te = np.where((fold == k) & (lib.tempo > 160) & (lib.level[:, i, 1] > .6))[0]
            raw, own = [], []
            for j, o in enumerate(STEMS):
                if o == name:
                    continue
                m = lib.scores(lib.vec(o)[te], lib.vec(name)[te])
                on = (lib.level[te][:, j, 1] > .6)[:, None]
                raw.append(on * (m - m.mean(0)) / m.std(0))
                a, b = project(model, o, lib.vec(o)[te]), project(model, name, lib.vec(name)[te])
                m = (a[:, 0] @ b[:, 0].T + a[:, 1] @ b[:, 1].T)
                own.append(on * (m - m.mean(0)) / m.std(0))
            for kind, z in (("COCOLA", sum(raw)), ("own", sum(own))):
                places[name, kind].append((z > np.diag(z)[:, None]).mean(1))
    print("Where the right stem lands among unknown artists (0 % = first, 50 % = guessing), and how often in the best 5 %")
    for (name, kind), p in places.items():
        p = np.concatenate(p)
        print(f"{name:7}{kind:8} n {len(p):4}  median {np.median(p):5.1%}   best 5 %: {np.mean(p < .05):4.0%}")
    final = train(lib, np.where(lib.tempo > 160)[0])
    np.savez(CACHE / "fitmodel.npz", **{f"{s}_{k}": v for s in STEMS for k, v in zip("wb", final[s])})
