"""Mixes out of the stem search.

  mix journey OUT.wav "start track" [--random]   one stem changes every 8 bars
  mix bootleg OUT.wav "song" ["beat"]            a song's vocals on another beat
  mix beats "song"                               the best beats for a song
"""
import argparse

import numpy as np
import soundfile as sf

from common import SR, STEMS, find, loud_rms, read, stretch
from fit import Library, pitch_class, song_tempo

BARS = 16


def fade(n, rising):
    r = np.sin(np.linspace(0, np.pi / 2, n))[:, None]
    return r if rising else r[::-1]


def save(path, x):
    peak = np.abs(x).max()
    sf.write(path, x * min(1.0, 0.97 / peak), SR, subtype="PCM_16")


class Journey:
    """Keeps four playing stems and swaps one after the other."""

    def __init__(self, lib, seed=None):
        self.lib, self.rng = lib, np.random.default_rng(seed) if seed is not None else None

    def choose(self, playing, slot, used, key, tempo):
        lib, name = self.lib, STEMS[slot]
        cand = lib.vec(name)
        z = []
        for s, i in playing.items():
            if s == slot or i is None:
                continue
            m = lib.scores(lib.vec(STEMS[s])[self.pool], cand)
            z.append((lib.scores(lib.vec(STEMS[s])[[i]], cand)[0] - m.mean(0)) / m.std(0))
        z = np.mean(z, 0)
        ok = (lib.level[:, slot, 1] >= (.5 if slot == 0 else .8)) & (np.abs(lib.tempo / tempo - 1) < .03)
        # Drums have no key. The others may be moved by one semitone.
        if slot != 1:
            ok &= np.abs(lib.shift(lib.pc, key)) <= 1
        ok[list(used)] = False
        artists = {(lib.tracks[i].get("artist") or "?") for i in used}
        ok &= np.array([(t.get("artist") or "?") not in artists for t in lib.tracks])
        idx = np.where(ok)[0]
        if self.rng is not None:
            return int(self.rng.choice(idx)), None
        b = idx[np.argmax(z[idx])]
        return int(b), float(z[b])

    def run(self, start, order, step=8):
        lib = self.lib
        self.pool = np.where(lib.tempo > 160)[0]
        a = lib.ids.index(start["id"])
        key, tempo = lib.pc[a], lib.tempo[a]
        bar = 240 / tempo * SR
        playing, used, log = {s: a for s in range(4)}, {a}, []
        total = (len(order) + 2) * step
        out = np.zeros((int(total * bar) + SR, 2), np.float32)
        x = self.stems(a, key, tempo)
        started = {s: 0 for s in range(4)}
        gain = {s: loud_rms(x[s]) for s in range(4)}
        sound = {s: x[s] for s in range(4)}
        log.append((0, "all", start["id"], None, 0))

        def write(slot, upto):
            """The stem of a slot from its start to bar `upto`, looped over its 16 bars."""
            y, b0 = sound[slot], started[slot]
            n, at = int(round((upto - b0) * bar)), int(round(b0 * bar))
            f = int(bar / 4) if slot in (1, 2) else int(bar)
            z = np.take(y, np.arange(n + f), axis=0, mode="wrap").copy()
            if b0:
                z[:f] *= fade(f, True)
            z[-f:] *= fade(f, False)
            out[at: at + len(z)] += z[: len(out) - at]

        for k, slot in enumerate(order):
            at = (k + 2) * step
            i, z = self.choose(playing, slot, used, key, tempo)
            write(slot, at)
            y = self.stems(i, key, tempo, slot)
            sound[slot] = y * (gain[slot] if gain[slot] > .02 else .12) / max(loud_rms(y), 1e-3)
            started[slot], playing[slot] = at, i
            used.add(i)
            move = 0 if slot == 1 else int(lib.shift(lib.pc[i], key))
            log.append((at, STEMS[slot], lib.ids[i], z, move))
        for slot in range(4):
            write(slot, total)
        return out, log, bar

    def stems(self, i, key, tempo, slot=None):
        t = self.lib.tracks[i]
        x = read(t, BARS)
        ratio = self.lib.tempo[i] / tempo
        want = int(round(BARS * 240 / tempo * SR))
        sel = range(4) if slot is None else [slot]
        out = []
        for s in sel:
            semis = 0 if s == 1 else int(self.lib.shift(self.lib.pc[i], key))
            y = stretch(x[s], ratio, semis)
            out.append(np.pad(y, ((0, max(0, want - len(y))), (0, 0)))[:want])
        return out if slot is None else out[0]


def beats_for(lib, song_i, max_shift=2, max_stretch=.22, melody=False):
    """Drops (drums and bass) for a song, best first: (place, score, semitones the song moves, tempo ratio)."""
    z = []
    part = "song" if melody else "vocals"
    songs = np.where(lib.song_level[:, 0, 1] > .5)[0]
    for name in ("no_vocals",) if not melody else ("drums", "bass"):
        m = lib.scores(lib.vec(part, True)[songs], lib.vec(name))
        z.append((lib.scores(lib.vec(part, True)[[song_i]], lib.vec(name))[0] - m.mean(0)) / m.std(0))
    z = np.mean(z, 0)
    move = lib.shift(lib.pc[song_i], lib.pc)
    ratio = lib.tempo / lib.tempo[song_i]
    ok = (np.abs(move) <= max_shift) & (np.abs(np.log(ratio)) < np.log(1 + max_stretch))
    ok &= (lib.level[:, 1, 1] > .8) & (lib.level[:, 2, 1] > .6) & (lib.tempo > 160)
    ok[song_i] = False
    idx = np.where(ok)[0]
    return [(int(i), float(z[i]), int(move[i]), float(ratio[i])) for i in idx[np.argsort(-z[idx])]]


def hits(x, hop=240):
    """Attacks of the kick and of the snare, 200 per second."""
    from scipy.signal import butter, sosfilt
    out = []
    for kind, f in (("lowpass", 120), ("highpass", 1500)):
        y = sosfilt(butter(4, f, kind, fs=SR, output="sos"), x.mean(1))
        y = y[: len(y) // hop * hop].reshape(-1, hop)
        d = np.maximum(0, np.diff(np.log(np.sqrt((y ** 2).mean(1)) + 1e-3)))
        out.append((d - d.mean()) / (d.std() + 1e-9))
    return np.array(out)


def offbeat(song_drums, beat_drums, sixteenth):
    """How many 16ths the song is late, by its own drums. The grid of rock songs is often a beat off,
    which nobody hears until a second drummer plays along."""
    a, b = hits(song_drums), hits(beat_drums)
    n = min(a.shape[1], b.shape[1])
    steps = np.arange(-32, 33) / 4
    c = np.array([(np.roll(a[:, :n], -int(round(k * sixteenth / 240)), 1) * b[:, :n]).mean() for k in steps])
    k = int(np.argmax(c))
    return (float(steps[k]) if c[k] > max(.1, c[32] + .05) else 0.0), float(c[32]), float(c[k])


def bootleg(lib, song_i, beat, move, ratio, melody=True):
    """8 bars of the song, 8 bars of the beat's track, 32 bars together."""
    song, base = lib.tracks[song_i], lib.tracks[beat]
    tempo = lib.tempo[beat]
    bar = 240 / tempo * SR
    half = lib.tempo[song_i] / song["bpm"]          # 2 when bars count double
    # The song's own bars are `half` times as long as the ones counted here
    s = read(song, BARS / half, lib.song[song_i] / half)
    b = read(base, BARS)
    late, before, after = offbeat(stretch(s[1], 1 / ratio, 0), b[1], bar / 16)
    if late:
        s = read(song, BARS / half, (lib.song[song_i] + late / 16) / half)
    print(f"song moved by {late:+.2f} 16ths, drums agree {before:.2f} -> {after:.2f}")
    sung = [stretch(s[k], 1 / ratio, move) for k in (0, 3)]
    n = int(round(BARS * bar))
    fit = lambda y: np.pad(y, ((0, max(0, n - len(y))), (0, 0)))[:n]
    voice, tune = map(fit, sung)
    beat_part = fit(b[1]) + fit(b[2])
    # Vocals about as loud as the beat's drums, like in a finished track
    g = .8 * loud_rms(b[1]) / max(loud_rms(voice), 1e-3)
    voice, tune = voice * g, tune * min(g, .6 * loud_rms(b[1]) / max(loud_rms(tune), 1e-3))
    first = beat_part + voice + (tune if melody else 0)
    second = beat_part + voice + fit(b[3]) * (.5 if melody else 1)
    eight = int(8 * 240 / song["bpm"] * SR / half)
    a = s.sum(0)[:eight]
    gap = np.zeros((SR // 2, 2), np.float32)
    level = loud_rms(first)
    return np.concatenate([a * level / max(loud_rms(a), 1e-3), gap, b.sum(0)[: int(8 * bar)], gap, first, second])


def main(argv):
    p = argparse.ArgumentParser(prog="stem-lab mix")
    p.add_argument("what", choices=("journey", "bootleg", "beats"))
    p.add_argument("args", nargs="+")
    p.add_argument("--random", action="store_true", help="same rules for key and tempo, but no score")
    p.add_argument("--vocals-only", action="store_true")
    a = p.parse_args(argv)
    lib = Library()
    if a.what == "journey":
        out, log, bar = Journey(lib, 3 if a.random else None).run(
            find(lib.tracks, a.args[1]), [3, 2, 1, 0, 3, 2, 1, 3, 2, 1])
        save(a.args[0], out)
        for at, slot, name, z, move in log:
            print(f"{int(at * bar / SR) // 60}:{int(at * bar / SR) % 60:02} {slot:7}{name[:60]:62}"
                  f"{'' if z is None else f'fit {z:+.1f}'}{f'  {move:+} st' if move else ''}")
        return
    i = lib.ids.index(find(lib.tracks, a.args[0 if a.what == "beats" else 1])["id"])
    best = beats_for(lib, i, melody=not a.vocals_only)
    if a.what == "beats":
        for j, z, move, ratio in best[:15]:
            print(f"fit {z:+.2f}  {move:+} st  tempo x{ratio:.2f}  {lib.ids[j]}")
        return
    if len(a.args) > 2:
        j = lib.ids.index(find(lib.tracks, a.args[2])["id"])
        best = [b for b in best if b[0] == j] or [(j, 0., int(lib.shift(lib.pc[i], lib.pc[j])), lib.tempo[j] / lib.tempo[i])]
    j, z, move, ratio = best[0]
    save(a.args[0], bootleg(lib, i, j, move, ratio, not a.vocals_only))
    print(f"{lib.ids[i]} on {lib.ids[j]}: fit {z:+.2f}, {move:+} st, tempo x{ratio:.2f}")
