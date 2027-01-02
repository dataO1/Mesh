"""Which stem of another track fits? COCOLA scores, plus simple rules.

COCOLA (Ciranni et al. 2024) gives every 5 s of a stem one vector. Two vectors
give a score for how well the sounds belong together, so the library can be
prepared once and a search is a matrix product.
"""
import argparse
import os
from concurrent.futures import ProcessPoolExecutor

import numpy as np

from common import CACHE, MODELS, SR, STEMS, find, library, read

CKPT = MODELS / "cocola_hp_v1.ckpt"
TEMPO = 174.0
MAJOR = {"C": 0, "C#": 1, "Db": 1, "D": 2, "Eb": 3, "D#": 3, "E": 4, "F": 5, "F#": 6, "Gb": 6, "G": 7,
         "Ab": 8, "G#": 8, "A": 9, "Bb": 10, "A#": 10, "B": 11}


def pitch_class(key):
    """Root of the major scale with the same notes."""
    return (MAJOR[key[:-1]] + 3) % 12 if key.endswith("m") else MAJOR[key]


def hpss_power(mag, size=31):
    """Same as librosa.decompose.hpss with its defaults, much faster."""
    def median(a):
        w = np.lib.stride_tricks.sliding_window_view(np.pad(a, ((0, 0), (size // 2, size // 2)), mode="symmetric"), size, axis=1)
        return np.partition(w, size // 2, axis=2)[:, :, size // 2]
    h, p = median(mag) ** 2, median(mag.T).T ** 2
    mask = h / np.maximum(h + p, 1e-20)
    return (mag * mask) ** 2, (mag * (1 - mask)) ** 2


def features(mono16k, tempo=TEMPO):
    """What COCOLA hears: mel spectra of the steady and of the percussive part.

    The hop follows the tempo. So tracks of different tempo give the same
    picture for the same rhythm, without stretching the audio.
    """
    import librosa
    hop = 160 * TEMPO / tempo
    s = librosa.stft(mono16k, n_fft=1024, win_length=400, hop_length=80)
    at = np.clip(np.round(np.arange(501) * hop / 80).astype(int), 0, s.shape[1] - 1)
    s = s[:, at]
    out = []
    for part in hpss_power(np.abs(s).astype(np.float32)):
        m = librosa.feature.melspectrogram(S=part, sr=16000, fmin=60.0, fmax=7800.0, n_mels=64)
        out.append(librosa.power_to_db(m, ref=np.max))
    return np.stack(out).astype(np.float16)


def load_weights():
    """Only tensors and the settings' enums, nothing else in the file may run."""
    import sys
    import types

    import torch
    if not CKPT.exists():
        raise SystemExit(f"Download COCOLA_HP_v1 from github.com/gladia-research-group/cocola to {CKPT}")
    mod = types.ModuleType("contrastive_model.constants")
    sys.modules.setdefault("contrastive_model", types.ModuleType("contrastive_model"))
    sys.modules["contrastive_model.constants"] = mod
    for name in ("Dataset", "EmbeddingMode", "ModelInputType", "ModelFeatureExtractorType", "FeatureExtractionTime"):
        setting = type(name, (), {"__init__": lambda self, *_: None, "__module__": mod.__name__})
        setattr(mod, name, setting)
        torch.serialization.add_safe_globals([setting])
    return torch.load(CKPT, map_location="cpu", weights_only=True)["state_dict"]


class Cocola:
    def __init__(self):
        import torch
        from efficientnet_pytorch import EfficientNet
        self.torch = torch
        sd = load_weights()
        net = EfficientNet.from_name("efficientnet-b0", include_top=False, in_channels=2)
        net.load_state_dict({k[len("encoder.encoder.model.0."):]: v for k, v in sd.items()
                             if k.startswith("encoder.encoder.model.0.")})
        self.net = net.eval()
        self.proj = torch.nn.Linear(1280, 512)
        self.proj.load_state_dict({k.split(".")[-1]: sd[f"encoder.projection.{k}"] for k in ("weight", "bias")})
        self.norm = torch.nn.LayerNorm(512)
        self.norm.load_state_dict({k: sd[f"layer_norm.{k}"] for k in ("weight", "bias")})
        self.w = sd["similarity.w"].numpy()

    def embed(self, feats, mode="both"):
        torch = self.torch
        x = torch.from_numpy(np.stack(feats)).clone()
        if mode == "harmonic":
            x[:, 1] = 0
        elif mode == "percussive":
            x[:, 0] = 0
        out = []
        with torch.no_grad():
            for b in x.split(64):
                out.append(torch.tanh(self.norm(self.proj(self.net(b).flatten(1)))))
        return torch.cat(out).numpy()

    def score(self, a, b):
        """Every row of `a` against every row of `b`."""
        return a @ self.w @ b.T


def window(x, bar, at_bar, tempo):
    """Features of 5 s (at 174 BPM) from `at_bar` on, [samples, 2] at 48 kHz."""
    from scipy.signal import resample_poly
    i, n = int(at_bar * bar), int(5.2 * SR * TEMPO / tempo)
    y = np.pad(x[i: i + n], ((0, max(0, n - len(x[i: i + n]))), (0, 0)))
    return features(resample_poly(y.mean(1), 1, 3).astype(np.float32), tempo)


def song_tempo(bpm):
    """Slow tracks count double, so that a bar of drum and bass and a bar of a
    140 BPM song are compared bar by bar."""
    return bpm * 2 if bpm < 100 else bpm


class Library:
    """The prepared library: what fits with what."""

    def __init__(self):
        z = np.load(CACHE / "vectors.npz")
        self.ids, self.v = [str(i) for i in z["ids"]], z["vecs"]
        tracks = {t["id"]: t for t in library()}
        self.tracks = [tracks[i] for i in self.ids]
        self.w = load_weights()["similarity.w"].numpy()
        self.pc = np.array([pitch_class(t["key"]) for t in self.tracks])
        self.tempo = np.array([song_tempo(t["bpm"]) for t in self.tracks])
        self.level, self.song, self.song_level = [], [], []
        for i in self.ids:
            f = np.load(CACHE / "index" / f"{i}.npz")
            first, song, lv = int(f["first"]), int(f["song"]), f["level"]
            self.level.append(_levels(lv[:, -first: -first + 16]))
            self.song.append(song)
            self.song_level.append(_levels(lv[:, song - first: song - first + 16]))
        self.level, self.song_level = np.array(self.level), np.array(self.song_level)

    def vec(self, name, song=False):
        """[tracks, 2 windows, 512]"""
        names = [(n, False) for n in DROP] + [(n, True) for n in SONG]
        k = names.index((name, song))
        return self.v[:, 2 * k: 2 * k + 2]

    def scores(self, a, b):
        """[tracks of a, tracks of b], both [n, 2, 512]. Without the part that a
        track gets from everybody: some sounds score high with anything."""
        s = sum(a[:, k] @ self.w @ b[:, k].T for k in (0, 1)) / 2
        return s

    def prior(self, name, song, against, chosen):
        """Mean and spread of the score a stem gets from the whole library."""
        s = self.scores(against[chosen], self.vec(name, song))
        return s.mean(0), s.std(0) + 1e-6

    def shift(self, have, want):
        """Semitones from key `have` to `want`, the short way (-6 to 5)."""
        return (want - have + 6) % 12 - 6


def _levels(lv):
    """Loudness of a stem's loud bars, and the share of bars it plays in."""
    if lv.shape[1] < 16:
        return np.zeros((4, 2))
    loud = np.percentile(lv, 75, axis=1)
    return np.stack([loud, (lv > 0.25 * loud[:, None]).mean(1) * (loud > 0.015)], 1)


DROP = ("vocals", "drums", "bass", "other", "no_vocals", "no_drums", "no_bass", "no_other")
SONG = ("vocals", "other", "song")


def main(argv):
    """Does the score find the stem that really belongs to a track?"""
    lib = Library()
    print(f"{len(lib.ids)} tracks. For every drop the stem that belongs to it is searched among all of the library.")
    for s, name in enumerate(STEMS):
        ok = np.where((lib.level[:, s, 1] > .6) & (lib.tempo > 160))[0]
        n = len(ok)
        rest, own = lib.vec("no_" + name)[ok], lib.vec(name)[ok]
        raw = lib.scores(rest, own)
        pairs = np.mean([lib.scores(lib.vec(o)[ok], own) for o in STEMS[1:] if o != name], 0)
        same = lib.pc[ok][:, None] == lib.pc[ok][None]
        for title, m in (("with the rest of the mix", raw), ("with single stems", pairs)):
            for norm in (False, True):
                z = (m - m.mean(0)) / m.std(0) if norm else m
                d = np.diag(z)[:, None]
                rank, inkey = (z > d).sum(1), ((z > d) & same).sum(1)
                print(f"{name:7} n {n:4} {title:25}{'normalised' if norm else '':11} first {np.mean(rank == 0):4.0%}"
                      f"  top 10 {np.mean(rank < 10):4.0%}  median place {np.median(rank) + 1:4.0f}"
                      f" | within the key: first {np.mean(inkey == 0):4.0%}, median {np.median(inkey) + 1:3.0f}"
                      f" of {np.median(same.sum(1)):3.0f}")
