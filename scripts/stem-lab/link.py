"""Finds stems to link, like the suggestion list could do by itself.

  link features                  notes, levels and hits at the drop of every track
  link train                     learns what belongs together from the tracks themselves
  link suggest OUT [SEED_COUNT]  random seeds, Mesh's own suggestion list, best links
  link songs OUT [SKIP]          songs from outside of drum and bass on its beats
  link journey OUT [COUNT]       random starts, one stem after the other moves on to the next track

A link keeps Mesh's rules: drop on drop, stretched to the host's tempo, no
change of pitch, level corrected by the LUFS of both whole tracks.
"""
import json
import re
import subprocess
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np

from common import CACHE, SR, STEMS, library, read, stretch

FEATURES = CACHE / "link"
BARS = 16
EDGES = 31.25 * 2 ** (np.arange(28) / 3)
# What a link replaces
SLOTS = {"vocals": (0,), "other": (3,), "vocals+other": (0, 3), "bass": (2,)}
MIN_KEY = .6          # below, the key is too often wrong
MAX_ENERGY = .2       # distance in the library's energy ranking
# Rules from the first 20 links that were judged by ear
LOW_HZ = 150
MAX_LOW = -12         # dB, lows a linked "other" or vocal may add to the rest: the bass stays alone
MAX_LOW_KEPT = -15    # dB, lows the host's "other" may have when the bass is linked
MIN_GAIN = 2          # dB, a linked stem must have more to say than the one it replaces
MAX_SLOWER = .95      # slowing a track down sounds bad, speeding it up does not
# dB, sidechain to the host's drums
DUCK = {0: 1, 2: 6, 3: 4}
NAMES = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"]


def extract(t):
    """Per stem: notes per half beat, level per half beat, attacks per 16th."""
    import librosa
    target = FEATURES / f"{t['id']}.npz"
    if target.exists():
        return
    x = read(t, BARS)
    half = BARS * 8
    notes, level, hits = np.zeros((4, half, 12)), np.zeros((4, half)), np.zeros((4, BARS * 16))
    for s in range(4):
        y = x[s].mean(1)
        cut = np.array_split(y, half)
        level[s] = [np.sqrt((c ** 2).mean()) for c in cut]
        e = np.log([np.sqrt((c ** 2).mean()) + 1e-3 for c in np.array_split(y, BARS * 16)])
        hits[s] = np.maximum(0, np.diff(e, prepend=e[0]))
        if s == 1 or level[s].max() < 1e-3:
            continue
        z = librosa.resample(y, orig_sr=SR, target_sr=11025, res_type="soxr_mq")
        c = np.abs(librosa.cqt(z, sr=11025, hop_length=512, fmin=librosa.midi_to_hz(28), n_bins=68)).T
        for h, part in enumerate(np.array_split(c, half)):
            v = (part ** 2).mean(0)
            pc = np.bincount((28 + np.arange(68)) % 12, v, 12)
            notes[s, h] = np.sqrt(pc / (pc.sum() + 1e-9))
    # Mean power per band of a third octave, 31 Hz to 16 kHz
    bands = np.zeros((4, len(EDGES) - 1))
    for s in range(4):
        y = x[s].mean(1)
        f = np.abs(np.fft.rfft(y[: len(y) // 8192 * 8192].reshape(-1, 8192) * np.hanning(8192), axis=1)) ** 2
        hz = np.fft.rfftfreq(8192, 1 / SR)
        bands[s] = [f[:, (hz >= a) & (hz < b)].mean(0).sum() for a, b in zip(EDGES, EDGES[1:])]
    np.savez(target, bands=bands.astype(np.float32), notes=notes.astype(np.float32), level=level.astype(np.float32), hits=hits.astype(np.float32))


class Links:
    def __init__(self):
        from fit import Library
        self.lib = Library()
        keys = {r[0]: r[3] for r in json.load(open(CACHE / "keys.json"))}
        energy = json.load(open(CACHE / "energy.json"))
        self.tracks = self.lib.tracks
        p = np.array([keys[i] for i in self.lib.ids])
        self.key, self.sure = p.argmax(1), p.max(1)
        self.energy = np.array([energy[str(t["track_id"])] for t in self.tracks])
        self.bpm = np.array([t["bpm"] for t in self.tracks])
        self.lufs = np.array([t["lufs"] if t.get("lufs") is not None else np.nan for t in self.tracks])
        f = [np.load(FEATURES / f"{i}.npz") for i in self.lib.ids]
        self.notes, self.level, self.hits, self.bands = (np.stack([z[k] for z in f])
                                                         for k in ("notes", "level", "hits", "bands"))
        # Share of the half beats in which a stem really plays, measured against its own track
        full = np.sqrt((self.level ** 2).sum(1)).mean(1)
        self.loud = self.level / full[:, None, None]
        self.active = (self.loud > .07).mean(2)
        self.cocola = {}
        for a in STEMS:
            for b in STEMS:
                m = self.lib.scores(self.lib.vec(a), self.lib.vec(b))
                self.cocola[a, b] = (m - m.mean(0)) / m.std(0)
        self.names = [set(re.split(r"\s*(?:,|&| feat\.? | x | vs\.? )\s*", (t.get("artist") or "").lower())) - {""}
                      for t in self.tracks]
        self.title = [re.sub(r"^\d+_|[^a-z0-9]", "", re.sub(r"^\d+_", "", i.lower())) for i in self.lib.ids]

    def double(self, host, donor):
        """Should the donor count in double time?"""
        r = np.log2(self.bpm[host] / self.bpm[donor])
        return r > .5

    def ratio(self, host, donor):
        """Factor on the length of the donor."""
        return self.bpm[donor] * (2 if self.double(host, donor) else 1) / self.bpm[host]

    def fits(self, host, donor, slot, journey=False):
        """Is there room for the stems in the host, and do they fill it? Checked before any score."""
        put, db = SLOTS[slot], lambda x: 10 * np.log10(x + 1e-12)
        stay = [s for s in range(4) if s not in put]
        low = EDGES[:-1] < LOW_HZ
        loud = self.loud.mean(2)
        new = self.bands[donor][list(put)].sum(0) * 10 ** ((self.lufs[host] - self.lufs[donor]) / 10)
        old, rest = self.bands[host][list(put)].sum(0), self.bands[host][stay].sum(0)
        if not journey and 1 / self.ratio(host, donor) < MAX_SLOWER:
            return False
        # On a journey the whole track follows, so the old stem may have been strong
        if not journey and db(new.sum()) - db(old.sum()) < MIN_GAIN:
            return False
        # The stems are not almost empty
        if any(loud[donor, s] < {0: .15, 2: .35, 3: .12}[s] for s in put):
            return False
        if 0 in put and (self.active[donor, 0] < .5 or self.active[host, 0] > .25):
            return False
        if slot == "vocals" and loud[host, 3] > .2:
            return False
        if 2 in put:
            return db(self.bands[host][[0, 3]].sum(0)[low].sum()) - db(rest.sum()) <= MAX_LOW_KEPT
        return db(new[low].sum()) - db(rest.sum()) <= MAX_LOW

    def donor_view(self, d, double):
        """Donor features on the host's beats."""
        if not double:
            return self.notes[d], self.loud[d], self.hits[d]
        at, a16 = np.arange(BARS * 8) // 2, np.arange(BARS * 16)
        h = np.where(a16 % 2 == 0, self.hits[d][:, a16 // 2], 0)
        return self.notes[d][:, at], self.loud[d][:, at], h

    def features(self, host, donor, slot):
        """How well the donor's stems sit on what stays of the host."""
        put = SLOTS[slot]
        stay = [s for s in (2, 3, 0) if s not in put and self.active[host, s] > .3]
        n, l, h = self.donor_view(donor, self.double(host, donor))
        iv, total = np.zeros(12), 1e-6
        for s in put:
            for q in stay:
                w = np.minimum(l[s], self.loud[host, q])
                w = w * (w > .05)
                for k in range(12):          # k semitones from the lower part to the upper one
                    lo, hi = (self.notes[host, q], n[s]) if q == 2 or s != 2 else (n[s], self.notes[host, q])
                    iv[k] += (w[:, None] * lo * np.roll(hi, -k, 1)).sum()
                total += w.sum()
        ours, theirs = self.hits[host][1] + self.hits[host][2] * (2 not in put), h[list(put)].sum(0)
        beat = np.corrcoef(ours, theirs)[0, 1] if theirs.std() > 1e-6 and ours.std() > 1e-6 else 0
        kept = [s for s in range(4) if s not in put and self.active[host, s] > .3]
        coc = np.mean([self.cocola[STEMS[a], STEMS[s]][host, donor] for s in put for a in kept]) if kept else 0
        return np.concatenate([iv / total, [beat, coc]])

    def donors(self, host, slot, own=False, energy=MAX_ENERGY):
        """Tracks that may give this link: the same key, similar energy, and the stems really play."""
        put = list(SLOTS[slot])
        need = np.array([.35 if s == 0 else .65 for s in put])
        ok = (self.key == self.key[host]) & (self.sure >= MIN_KEY)
        ok &= np.abs(self.energy - self.energy[host]) <= energy
        ok &= (self.active[:, put] >= need).all(1) & np.isfinite(self.lufs)
        for i in np.where(ok)[0]:
            if i != host and (self.names[i] & self.names[host] or self.title[i] == self.title[host]):
                ok[i] = False
        ok[host] = own and ok[host]
        return np.where(ok)[0]


def train(links):
    """Own stems against those of other tracks in the same key. Tested on hosts the model has not seen."""
    from sklearn.linear_model import LogisticRegression
    from sklearn.pipeline import make_pipeline
    from sklearn.preprocessing import StandardScaler
    rng, out = np.random.default_rng(0), {}
    for slot in SLOTS:
        rows, y, host_of = [], [], []
        for h in np.where(links.sure >= MIN_KEY)[0]:
            d = links.donors(h, slot, own=True, energy=1)
            if h not in d or len(d) < 6:
                continue
            other = rng.choice(d[d != h], min(12, len(d) - 1), replace=False)
            for i in (h, *other):
                rows.append(links.features(h, i, slot))
                y.append(i == h)
                host_of.append(h)
        x, y, host_of = np.array(rows), np.array(y), np.array(host_of)
        fold = np.unique(host_of, return_inverse=True)[1] % 5
        line = f"{slot:13} {y.sum():3} hosts"
        for name, cols in (("notes", slice(0, 12)), ("beat", slice(12, 13)), ("COCOLA", slice(13, 14)),
                           ("all", slice(0, 14))):
            p = np.zeros(len(y))
            for k in range(5):
                m = make_pipeline(StandardScaler(), LogisticRegression(C=.3, class_weight="balanced"))
                p[fold == k] = m.fit(x[fold != k][:, cols], y[fold != k]).predict_proba(x[fold == k][:, cols])[:, 1]
            wins = np.concatenate([p[(host_of == h) & ~y] < p[(host_of == h) & y] for h in np.unique(host_of)])
            line += f"  {name} {wins.mean():.0%}"
        # A link counts as good from the level that half of the tracks' own stems reach
        level = float(np.median(p[y]))
        m = make_pipeline(StandardScaler(), LogisticRegression(C=.3, class_weight="balanced")).fit(x, y)
        out[slot] = (m, level)
        print(line + f"  threshold {level:.2f}, others above it {np.mean(p[~y] >= level):.0%}", flush=True)
    return out


def best(links, models, host, slot, journey=False):
    m, level = models[slot]
    d = np.array([i for i in links.donors(host, slot) if links.fits(host, i, slot, journey)], int)
    if not len(d):
        return []
    p = m.predict_proba(np.array([links.features(host, i, slot) for i in d]))[:, 1]
    return [(float(p[i] - level), int(d[i]), float(p[i])) for i in np.argsort(-p)]


def duck(x, drums, bpm, amount):
    """Mesh's sidechain, rendered into a stem."""
    import soundfile as sf
    import tempfile
    n = min(len(x), len(drums))
    with tempfile.TemporaryDirectory() as d:
        sf.write(f"{d}/a.wav", np.concatenate([x[:n], drums[:n]], 1), SR, subtype="FLOAT")
        p = subprocess.run(["target/release/examples/bake_sidechain", f"{d}/a.wav", f"{d}/b.wav", str(bpm), str(amount)],
                           check=True, capture_output=True, text=True)
        return sf.read(f"{d}/b.wav", dtype="float32", always_2d=True)[0], float(p.stdout.split()[-1])


def render(links, host, donor, slot, path, sidechain=True):
    """The donor alone, the host alone, then both linked, 8 + 8 + 16 bars."""
    import soundfile as sf
    a, b = links.tracks[host], links.tracks[donor]
    x = read(a, BARS)
    double = links.double(host, donor)
    y = read(b, BARS / (2 if double else 1))
    gain = 10 ** ((links.lufs[host] - links.lufs[donor]) / 20)
    mix = x.copy()
    for s in SLOTS[slot]:
        z = stretch(y[s], x.shape[1] / y.shape[1]) * gain
        z = np.pad(z, ((0, max(0, x.shape[1] - len(z))), (0, 0)))[: x.shape[1]]
        mix[s], depth = duck(z, x[1], a["bpm"], DUCK[s]) if sidechain else (z, 0)
        if sidechain:
            print(f"   {STEMS[s]:7}{depth:4.1f} dB  {path.name}")
    eight, gap = int(round(8 * a["bar"])), np.zeros((SR // 2, 2), np.float32)
    only = y.sum(0)[: int(round(8 * b["bar"]))] * gain
    out = np.concatenate([only, gap, x.sum(0)[:eight], gap, mix.sum(0)]) * 10 ** ((-12 - links.lufs[host]) / 20)
    sf.write(path, out / max(1, np.abs(out).max()), SR, subtype="PCM_24")


def short(links, i):
    return re.sub(r"[^\w-]+", "-", re.sub(r"^\d+_", "", links.lib.ids[i]))[:38].strip("-")


def key_name(k):
    return NAMES[k % 12] + ("m" if k > 11 else "")


def songs(links, models, out, skip=0):
    """Every song looks for its best beat among all drum and bass tracks. Leaves out the first `skip`."""
    beat = (links.bpm >= 165) & (links.bpm <= 180) & (links.active[:, 1] > .8)
    found = []
    for h in np.where(beat & (links.sure >= MIN_KEY))[0]:
        for slot in ("vocals", "other", "vocals+other"):
            for over, d, p in best(links, models, h, slot):
                if over >= 0 and not 160 <= links.bpm[d] <= 180:
                    found.append((over, slot, h, d, p))
    print(f"{len({f[3] for f in found})} songs with a beat above the threshold")
    jobs, donors, hosts = [], set(), set()
    for over, slot, h, d, p in sorted(found, reverse=True):
        if d in donors or h in hosts:
            continue
        donors.add(d)
        hosts.add(h)
        if skip < len(donors) <= skip + 8:
            jobs.append((links, h, d, slot, out / f"{len(donors)}_{slot.replace('+', '-and-')}_{short(links, d)}_ON_{short(links, h)}.flac"))
        if len(donors) <= 25:
            print(f"{p:.2f} {slot:13}{key_name(links.key[h]):4}tempo {links.bpm[d]:.0f} to {links.bpm[h]:.0f}  {links.lib.ids[d][:55]}  ON  {links.lib.ids[h][:45]}")
    return jobs


def plays_on(links, i, bars=32):
    """No break within the bars after the drop that a journey uses."""
    z = np.load(CACHE / "index" / f"{links.lib.ids[i]}.npz")
    level = np.sqrt((z["level"][:, -int(z["first"]):][:, :bars] ** 2).sum(0))
    return len(level) == bars and level.min() > .35 * np.median(level)


def journey(links, models, start, path, used, tracks=5, step=8):
    """First "other", then the vocals, then drums and bass move on to the next track. So never more than two
    tracks play. All in one key, levels by the LUFS of the whole tracks."""
    import soundfile as sf
    chain = [start]
    while len(chain) < tracks:
        # Everything runs at the tempo of the fastest track, so nothing is slowed down
        span = lambda d: max(links.bpm[chain + [d]]) / min(links.bpm[chain + [d]])
        nxt = [(p, d) for over, d, p in best(links, models, chain[-1], "other", True) if over >= 0 and span(d) <= 1.42 and d not in used and plays_on(links, d)
               and not any(d == c or links.names[d] & links.names[c] or links.title[d] == links.title[c] for c in chain)]
        if not nxt:
            break
        chain.append(max(nxt)[1])
    if len(chain) < tracks:
        return False
    used |= set(chain)
    tempo = float(max(links.bpm[chain]))
    bar = 240 / tempo * SR
    total = step * (3 * (len(chain) - 1) + 4)
    out = np.zeros((int(total * bar) + SR, 2), np.float32)
    enter = lambda k, s: 0 if k == 0 else step * (3 * k - 1 + {3: 0, 0: 1, 1: 2, 2: 2}[s])
    before = None
    for k, i in enumerate(chain):
        t = int((enter(k, 3)) * bar / SR)
        print(f"   {t // 60}:{t % 60:02}  {links.bpm[i]:.0f} to {tempo:.0f} BPM  {links.lib.ids[i]}")
        x = read(links.tracks[i], 32)
        gain = 10 ** ((-12 - links.lufs[i]) / 20)
        want = int(round(32 * bar))
        with ThreadPoolExecutor(4) as ex:
            moved = list(ex.map(lambda y: stretch(y, want / len(y)), x))
        for s in range(4):
            a, b = enter(k, s), enter(k + 1, s) if k + 1 < len(chain) else total
            y = moved[s]
            if s == 3 and before is not None:
                # Until its own drums come, "other" makes room for those of the track before
                n = int(round(2 * step * bar))
                old = np.take(before, np.arange(n) + int(round(3 * step * bar)), axis=0, mode="wrap")
                y = np.concatenate([duck(y[:n], old, tempo, DUCK[3])[0], y[n:]])
            y = np.pad(y, ((0, max(0, want - len(y))), (0, 0)))[:want]
            # Counted from the bar the track came in, so its own stems stay together
            first = enter(k, 3)
            f = int(bar / 16)
            at, n = int(round(a * bar)), int(round((b - a) * bar)) + f
            z = np.take(y, np.arange(n) + int(round((a - first) * bar)), axis=0, mode="wrap") * gain
            ramp = np.linspace(0, 1, f)[:, None]
            if k:
                z[:f] *= ramp
            z[-f:] *= ramp[::-1]
            out[at: at + n] += z[: len(out) - at]
        before = moved[1]
    sf.write(path, out / max(1, np.abs(out).max()), SR, subtype="PCM_24")
    return True


def render_all(jobs):
    with ThreadPoolExecutor(6) as ex:
        list(ex.map(lambda j: render(*j), jobs))


def main(argv):
    if argv[:1] == ["features"]:
        FEATURES.mkdir(exist_ok=True)
        with ProcessPoolExecutor(12) as ex:
            list(ex.map(extract, library(), chunksize=4))
        return
    links = Links()
    models = train(links)
    if argv[:1] == ["train"]:
        return
    out, count = Path(argv[1]), int(argv[2]) if len(argv) > 2 else 8
    out.mkdir(parents=True, exist_ok=True)
    if argv[0] == "songs":
        render_all(songs(links, models, out, int(argv[2]) if len(argv) > 2 else 0))
        return
    if argv[0] == "journey":
        done, used, keys = 0, set(), set()
        for i in np.random.default_rng(2028).permutation(np.where(links.sure >= .8)[0]):
            if done >= (int(argv[2]) if len(argv) > 2 else 3):
                return
            # Every second one starts outside of drum and bass, each in another key
            if i in used or links.key[i] in keys or not plays_on(links, i) or (done % 2 == 1) != bool(links.bpm[i] < 150):
                continue
            path = out / f"{done + 1}_{key_name(links.key[i])}_{short(links, i)}.flac"
            if journey(links, models, int(i), path, used):
                print(path.name, flush=True)
                done += 1
                keys.add(links.key[i])
        return
    by_id = {t["track_id"]: i for i, t in enumerate(links.tracks)}
    good = np.where(links.sure >= MIN_KEY)[0]
    seeds = np.random.default_rng(2028).choice(good, count, replace=False)
    lines = subprocess.run(["target/release/examples/suggest_probe", str(CACHE / "collection-copy"),
                            str(CACHE / "keys.tsv"), *(str(links.tracks[s]["track_id"]) for s in seeds)],
                           capture_output=True, text=True, check=True).stdout
    found, hosts = [], {}
    for line in lines.splitlines():
        part = line.split("\t")
        if len(part) == 3 and int(part[1]) in by_id:
            hosts.setdefault(by_id[int(part[1])], by_id[int(part[0])])
    for h, seed in hosts.items():
        if links.sure[h] < MIN_KEY:
            continue
        for slot in SLOTS:
            for over, d, p in best(links, models, h, slot)[:1]:
                found.append((over, slot, h, d, p, seed))
    print(f"\n{count} random seeds, {len(hosts)} suggested tracks, "
          f"{len({f[2] for f in found if f[0] >= 0})} of them with a link above the threshold")
    jobs = []
    for slot in SLOTS:
        used = set()
        for over, _, h, d, p, seed in sorted((f for f in found if f[1] == slot), reverse=True):
            if over < 0 or len(used) >= 6 or h in used or d in used:
                continue
            used |= {h, d}
            jobs.append((links, h, d, slot, out / f"{slot.replace('+', '-and-')}_{len(used) // 2}_{short(links, d)}_ON_{short(links, h)}.flac"))
            print(f"{slot:13}{p:.2f}  {key_name(links.key[h])}  tempo {links.bpm[d]:.0f} to {links.bpm[h]:.0f}"
                  f"  energy {links.energy[d]:.2f} / {links.energy[h]:.2f}\n    {links.lib.ids[d]}\n    on {links.lib.ids[h]}"
                  f"\n    suggested after {links.lib.ids[seed]}")
    render_all(jobs)
