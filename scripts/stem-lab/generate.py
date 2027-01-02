"""Magenta RealTime 3: a new bass, drum or "other" stem for a track.

Every example plays the same bars three times: original, without the stem,
with the generated stem.
"""
import argparse
import subprocess
import tempfile

import numpy as np
import soundfile as sf

from common import MODELS, SR, STEMS, find, library, loud_rms, read

MODEL = MODELS / "magenta-rt3-base-f16.gguf"
URL = "https://huggingface.co/audio-cpp/Magenta-RealTime-3-GGUF/resolve/main/magenta-rt3-base-f16.gguf"
# The model plays ahead: what belongs to a moment is in its output this many
# seconds earlier (8 frames of 40 ms, minus the one the codec drops). Measured
# on generated drums against the original ones: 277 to 282 ms.
LEAD = 0.28


def run(mix, role, seed=0, prompt=None, style=None, options=()):
    """The raw answer of the model to `mix` ([samples, 2])."""
    if not MODEL.exists():
        MODEL.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["curl", "-fL", "-o", str(MODEL) + ".part", URL], check=True)
        (MODEL.parent / (MODEL.name + ".part")).rename(MODEL)
    with tempfile.TemporaryDirectory() as d:
        sf.write(f"{d}/in.wav", mix, SR, subtype="FLOAT")
        cmd = ["audiocpp_cli", "--model", str(MODEL), "--family", "magenta_realtime_3", "--task", "gen",
               "--backend", "cuda", "--threads", "4", "--audio", f"{d}/in.wav", "--out", f"{d}/out.wav",
               "--request-option", f"target_role={role}", "--request-option", f"seed={seed}"]
        if style is not None:
            sf.write(f"{d}/style.wav", style, SR, subtype="FLOAT")
            cmd += ["--voice-ref", f"{d}/style.wav"]
        elif prompt:
            cmd += ["--text", prompt]
        for o in options:
            cmd += ["--request-option", o]
        p = subprocess.run(cmd, capture_output=True, text=True)
        if p.returncode:
            raise RuntimeError(p.stderr[-2000:] or p.stdout[-2000:])
        y, sr = sf.read(f"{d}/out.wav", dtype="float32", always_2d=True)
    assert sr == SR
    return np.pad(y, ((0, max(0, len(mix) - len(y))), (0, 0)))[: len(mix)]


def generate(stems, role, bar, lead=None, prime_bars=8, guide=0.0, **kw):
    """A stem for `stems` ([4, samples, 2]). The last bars are played to the
    model first, so it already knows the music at the first bar.

    `guide` mixes the old stem in quietly. Without drums the model cannot know
    where the 1 is and may put the kick on the off-beat."""
    lead = LEAD if lead is None else lead
    mix = stems.sum(0) - (1 - guide) * stems[STEMS.index(role)]
    n, prime, tail = mix.shape[0], int(round(prime_bars * bar)), SR
    fed = np.concatenate([mix[n - prime:], mix, mix[:tail]])
    y = run(fed * 0.7, role, **kw)
    at = prime - int(round(lead * SR))
    y = y[at: at + n]
    # As loud as the stem it replaces
    return y * (loud_rms(stems[STEMS.index(role)]) / max(loud_rms(y), 1e-4))


def main(argv):
    p = argparse.ArgumentParser(prog="stem-lab generate")
    p.add_argument("track", help="part of the file name")
    p.add_argument("out")
    p.add_argument("--role", default="bass", choices=STEMS[1:])
    p.add_argument("--prompt")
    p.add_argument("--bars", type=int, default=16)
    p.add_argument("--seed", type=int, default=0)
    a = p.parse_args(argv)
    t = find(library(), a.track)
    x = read(t, a.bars)
    i = STEMS.index(a.role)
    y = generate(x, a.role, t["bar"], seed=a.seed, prompt=a.prompt, style=None if a.prompt else x[i])
    full, without = x.sum(0), x.sum(0) - x[i]
    z = np.concatenate([full, without, without + y])
    sf.write(a.out, z / max(1.0, np.abs(z).max() / 0.98), SR, subtype="PCM_16")
