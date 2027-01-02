# Stem processing: research, measurements, experiments

Started 2027-01-02, branch `stem-lab`. This is the collection of everything
found so far, also of what was rejected. Rules for all ideas: what runs live
must run on the Orange Pi 5, heavy work belongs into mesh-cue, and every new
piece of data has to go through import, re-analysis, database, USB export and
player.

Try the experiments with `nix run .#stem-lab` (needs an Nvidia card for the
generated stems). The scripts are in `scripts/stem-lab`, downloads and results
in `~/.cache/mesh-stem-lab`. They only read the collection.

## Results

All numbers below are measured. Verdicts by ear are marked.

### Key detection: the best find

446 clips of GiantSteps+ with hand-checked keys, and the 1118 tracks of the library.

| Right key | All 446 | Bass music, 57 |
|---|---|---|
| Mesh today (Essentia, `edma`) | 76 % | 63 % |
| Mesh today, always minor | 76 % | 72 % |
| Own small model, whole mix | 80 % | 82 % |
| Keysh (weights not for commercial use) | 88 % | 82 % |

Bass music is drum and bass, dubstep, breaks and glitch hop. 57 clips are few,
so differences below about 10 points mean nothing there. The own model was
tested on clips it had not seen. Keysh's author gives 78 % on GiantSteps+, here
only clips with one clear key count.

- **The library has many wrong keys.** Mesh calls 31 % of the tracks major, Keysh 2 %. In 24 % of all tracks both find the same root and only disagree about major or minor. Where the two differ on GiantSteps+, Keysh is right in 68 % and Mesh in 16 %. This has not been checked by ear on library tracks.
- **Almost 100 % is possible for part of the tracks.** When Keysh is more than 80 % sure (51 % of the clips) it is right in 98 %. For the own model 95 % sure means 98 % right (26 to 36 % of the clips). So the key needs a confidence next to it.
- **Stems do not help.** On 124 separated clips Keysh gets 83 % from the mix, 85 % without drums, 70 % from "other", 68 % from the bass. Mesh gets worse without drums. The own model gets 72 % from the mix and 70 to 79 % from all stems. Differences of a few points are chance.
- The own model (`keymix.py`) has 146 numbers: the share of every note in three registers, counted from the root. It trains in seconds, and could be written in Rust without any library.

### T10, generated stems

Magenta RealTime 3, 12 tracks, bass, drums and other. About 9 s for 20 s of
audio on an RTX 5090 laptop.

- Its output comes 280 ms early, corrected in `generate.py`.
- Without the drums it cannot know where the 1 is, and often sets the kick on another 16th. Mixing in the old stem at a quarter of its level as a hint raises the agreement of the attacks with the original drums from 0.35 to 0.56.
- The hint does not help the other stems much. Bass notes agree with the original at 0.82 (0.78 without), and transposing would improve the match in 7 of 12 cases (9 of 12 without). So the harmony is often off.
- Metalcore and neuro drums agree least.

Heard by the user: not liked at all.

### T8, stem search

COCOLA vectors for 1118 tracks. Test: take a stem away and look for it in the
library by the rest of its track. Guessing puts it in the best 5 % in 5 % of cases.

| In the best 5 % | Vocals | Drums | Bass | Other |
|---|---|---|---|---|
| COCOLA | 15 % | 11 % | 14 % | 15 % |
| Own layer on top, trained on the library, unknown artists | 21 % | 13 % | 15 % | 19 % |

Better than guessing, far from dependable. It can sort out bad matches but not
name the best one. In the bootleg lists the first 13 beats lie within 0.1, so
the order there is close to chance. Key, tempo, energy and a pair of ears still
decide. The search itself costs almost nothing.

Heard by the user: the mix of the journeys is bad. The stems were matched by plain
RMS to the first track's stem in that slot, not by LUFS.

### T11, bootlegs

Five Bring Me the Horizon songs on drum and bass beats.

- **Tempo decides first.** 143 to 149 BPM stretched to 174 is 17 to 22 % faster. "Can You Feel My Heart" (128 BPM) has no beat in range at all.
- **Heard by the user:** Throne works really well. Sleepwalking, Empire and Kingslayer do not match.
- **Cause, two errors in exactly these three.** The drum comparison (`offbeat` in `mix.py`) moved them by 4 to 6 16ths away from the drop marker, and nothing supports that move. Mesh also has a wrong major for one of the two tracks. By Keysh's keys they needed 3, 5 and -3 semitones and got 0, 2 and 0. Throne and Doomed had neither error.
- The songs were picked by hand, and for four of the seven also the beat, out of the top of the list. So this was no test of an automatic search.

### Automatic links (`link.py`)

Rules as in Mesh: drop on drop, host tempo, no change of pitch, gain by the LUFS of
both whole tracks. Hard conditions: the same key by Keysh with at least 60 %
confidence, energy rank within 0.2, the stems really play at the drop, another
artist. Tempo is open, slow donors count in double time.

The score learns from the tracks themselves: a track's own stem against stems of
other tracks in the same key. Share of pairs in which the own stem wins, on hosts
the model had not seen (50 % is guessing):

| | Hosts | Notes per half beat | Attacks | COCOLA | All |
|---|---|---|---|---|---|
| Vocals | 100 | 52 % | 62 % | 63 % | 62 % |
| Other | 417 | 68 % | 57 % | 64 % | 72 % |
| Vocals and other | 37 | 77 % | 66 % | 63 % | 79 % |
| Bass | 678 | 58 % | 64 % | 63 % | 72 % |

Notes per half beat say more than the key alone, except for vocals. The threshold
is the score that half of the own stems reach. 16 to 38 % of random stems in the
same key pass it too, so it is a first filter and not proof of a good link.

- 8 random seeds, Mesh's suggestion engine with Keysh's keys on a copy of the database, both sliders in the middle: 180 suggested tracks, 127 with a link above the threshold.
- Songs outside 160 to 180 BPM on drum and bass beats: 76 found one. Fourth place, found without help: "Can You Feel My Heart" on Current Value, 128 to 177 BPM.
- Rubber Band's command line turns a file down when its output clips. All mixes before this (T8, T11) had stretched stems that could be too quiet. Fixed in `common.py`.

#### What the first 20 verdicts taught

The user liked 10 of 20 links without reservation. These rules keep all 10 and drop
every rejected one. They were made from the same 20, so new links have to confirm them.

| Rule | Evidence |
|---|---|
| Lows below 150 Hz of a linked "other" stay 12 dB under the rest | liked: -13.8 dB or less. Disliked or not mentioned: -6.5 to -10 dB |
| A bass link only if the host's "other" has hardly any lows (-15 dB) | The host's own bass was muted, its share in the files is 0.00. But in neuro much of the bass sits in "other", -5 dB, so two basses were heard |
| The linked stem is at least 2 dB louder than the one it replaces | liked: +2 to +55 dB |
| No vocals over vocals, and "vocals+other" needs real vocals | host or donor vocals playing in less than half of the time |
| Vocals only where the host's "other" is quiet | one case out of key, its host had a strong "other" |
| Never more than 5 % slower, any amount faster | drum and bass at 125 BPM sounded bad, techno at 174 good |

Sidechain: [3 to 6 dB, attack 1 to 5 ms, release 50 to 150 ms](https://www.edmprod.com/sidechain-compression/)
are common for bass under a kick. Mesh's new effect `sidechain` is rendered into linked stems: bass 6 dB,
other 4 dB, vocals 1 dB at strong hits of the host's drums.

## Instant bootleg, how it could work

1. At import: find the parts of each song with strong vocals or melody, their key with confidence, tempo and true 1.
2. When the suggestion list loads, take the tracks that fit the sliders as beats. For each, look for a song in the library that fits in key (up to 2 semitones), tempo (up to 20 %, also half and double) and energy.
3. Show such a pair as one row with a mark. Loading it loads the beat and links the song's vocals and melody.
4. The stem link exists already, also its export to USB. New are the search, the mark, the correction of the 1 and a start position per link.

Data that would make it better, in this order: a right key with confidence, the
true 1 of songs, sung phrases, the notes of the vocals per bar (so that a
phrase can be compared with the chords under it, which says more than the key),
and your own verdicts on pairs.

## What we could build ourselves

| | What | Why it is possible | Effort |
|---|---|---|---|
| B1 | Key model with confidence | done as a prototype, 146 numbers | small |
| B2 | Finding the true 1 from the drum stem | kick and snare on the separated drums, the comparison in `mix.py` made three songs worse, so it needs another way | small |
| B3 | Attack list per stem | grid plus SuperFlux. Opens chop, stutter, shuffle, drum morph | small |
| B4 | Fills and repeating bars | bar similarity per stem, a fill is the bar that differs | small |
| B5 | Notes of vocals against chords of the beat | note shares per bar from B1's first half, compared per bar | medium |
| B6 | Fit score from own verdicts | every kept or removed stem link is a label. 1131 tracks alone were too little | medium, needs use |
| B7 | Bass and melody as notes | pitch trackers work on single voices, distorted basses are hard | large, uncertain |
| B8 | Own stem generator | no data and no computing time for it | not sensible |

## Data

**Have:** four stems per track, 48 kHz, fully in memory for up to four decks.
Tempo, beat grid, key, loudness, drop marker, cues, loops, stem links, waveform
peaks, MuQ-MuLan vector (512) of the whole mix, intensity, energy share per
stem, play history.

**Lost today:** the High quality splitter (BS-Roformer SW) separates six stems.
Mesh adds guitar and piano to "other" and does not keep them.

**Can be computed from stems:** hits per 16th, the usual bar and the fills,
bass notes, notes per beat, sung phrases, levels per bar, which bars can replace
each other, COCOLA vectors per stem, tuning.

**Can be made:** one-shots, endless pads, reversed tails, new drum patterns
from the track's own hits, new stems from a model.

### Measured in the library (1131 tracks, simple detectors, random samples)

| | |
|---|---|
| Drop marker set | 1118 tracks |
| Tempo 170 to 178 | 85 % |
| Drum hits away from the 16th grid | 1.0 ms (median of 64 tracks) |
| Beats in which the vocals are silent | 57 % |
| Same, drums / bass / other | 16 % / 27 % / 0 % |
| Drops with a clear drum fill | 82 % of 80 |
| The least usual of 8 bars is bar 7 or 8 | 86 % |
| Two drops on top of each other: 16ths of the sparser bass that hit the other bass | 95 % |
| ... overlap of the two basses in time and frequency | 36 % |
| Snare on 2 and 4 / kick on 1 | 85 % / 94 % |

## Ideas

State: **test** = rendered in this branch, **next** = worth a prototype,
**open** = interesting, not decided, **no** = rejected.

| | Idea | State | Where it runs | Notes |
|---|---|---|---|---|
| T1 | Fill: a real fill plays into the next 1 | next | find in mesh-cue, play on the Pi | part of the transition chain, see below |
| T2 | Clash guard: overlapping vocals or basses, the outgoing one makes room | next | Pi (levels only) | [Mosaikbox](https://zenodo.org/records/14877463): rule-based stem removal made mixes clearly better, 30 listeners, drum and bass |
| T3 | Pre-verb: reversed hall of what comes next | next | render in a background thread on load, play on the Pi | [about the effect](https://splice.com/blog/what-is-reverse-reverb/) |
| T4 | Drum morph: kick, then snare, then hats change from A to B on one knob | next | Pi | [Redrumming](https://audiolabs-erlangen.de/resources/MIR/2018-ISMIR-LBD-Redrum). Works by grid position, see the table above |
| T5 | Chord glide: pads of A slide note by note into pads of B | open | background thread | [Audio Transport](https://arxiv.org/abs/1906.06763), real time, blurs attacks. [Code](https://github.com/sportdeath/audio_transport) |
| T6 | Drums ring in the chords of the other deck | open | Pi, tuned resonators | [Tessera](https://magneticmag.com/2026/07/audio-damage-tessera/) does it with chords set by hand |
| T7 | Endless pad: holds a chord without a loop point | open | background thread | [Sines, transients, noise](https://arxiv.org/abs/2210.14041) |
| T8 | Stem finder: which stem of the library fits | **test** | vectors in mesh-cue, search on the Pi is one matrix product | see results |
| T9 | Mosaic: a sound rebuilt from grains of another track | open | too heavy for the Pi live | [The Concatenator](https://arxiv.org/abs/2411.04366) |
| T10 | New stems from a model | **test** | mesh-cue with a strong card | see results |
| T11 | Instant bootleg: a known song on a beat that fits the set | **test** | search as T8, stretch as for linked stems | see results |
| N1 | Bass trade: two basses take turns | no | | tried in a similar way in mesh-vst, never sounded musical |
| N2 | Drop shadow: build-up out of the incoming drop | open | | only for real transitions, not for blends. Key move and drop markers can tell which one it is |
| N3 | Cross follower: drums of B move the synths of A | open | Pi | use: ducking the outgoing synths to the incoming groove |
| N4 | Double drop scout | no | | the suggestion list does this already |
| N5 | Shift only the notes that clash | no for now | | keys in a set fit already, and a wrong key makes it worse. Needs a dependable note analysis first |

### T1 and T3 as one transition chain

One knob for the incoming track, the further the more: first the hall of the
coming phrase, reversed, from "other" or the vocals, whichever has more energy
in the first bars of the incoming track. From the middle on also a fill of the
incoming track's drums in the last bar. Both are rendered when the track loads,
the knob only sets levels. So it costs the Pi nothing but memory (a 4-bar swell
at 174 BPM is 2 MB).

### Chopping and arranging

Hits are on the grid, so a slice is a grid position plus the exact attack, and
no live onset detection is needed.

| | Idea | Needs |
|---|---|---|
| C1 | Chop mode: the 8 pads play the kicks, snares and hats of the loaded drum stem, or sung syllables | attack times per stem (SuperFlux), sorted by sound |
| C2 | Break shuffle: 16ths of the same kind change places, so the kick stays a kick | the kind of every hit |
| C3 | Stutter that knows the hit: repeats the last snare, not the last 1/8 | attack times |
| C4 | Endless section: jumps between bars that sound the same, so an intro lasts as long as wanted | bar similarity ([Infinite Jukebox](https://musicmachinery.com/2012/11/12/the-infinite-jukebox/) principle) |
| C5 | Short edit: shortens a track to intro, build-up and drop | bar similarity and sections |
| C6 | Vocal throws: the last sung word echoes into a pause | sung phrases |

## Essentia

Mesh uses RhythmExtractor2013, OnsetDetectionGlobal, KeyExtractor,
LoudnessEBUR128 and some spectral values. [All algorithms](https://essentia.upf.edu/algorithms_reference.html)
run in the analysis (AGPL, mesh-cue only). Useful and unused:

| Algorithm | For |
|---|---|
| SuperFluxExtractor, Onsets | attack times per stem: C1 to C3, drum morph, envelope follower without delay |
| ChordsDetectionBeats, HPCP, NNLSChroma | notes and chords per beat: T5, T6 |
| TuningFrequencyExtractor | tracks that are not at 440 Hz: keys between two keys |
| PitchYinProbabilistic, PitchMelodia, PitchContourSegmentation | bass line and sung melody as notes |
| CrossSimilarityMatrix, ChromaCrossSimilarity | bars that sound the same: C4, C5, fills |
| SBic, NoveltyCurve | section borders |
| ClickDetector, SaturationDetector, GapsDetector, HumDetector, FalseStereoDetector, TruePeakDetector | a file check at import |
| FadeDetection, StartStopSilence | trimming intros and outros |
| LoopBpmConfidence | is a loop cut cleanly |
| SineSubtraction, SpsModelAnal/Synth, HarmonicMask | splitting a stem into tone and noise for T5 and T7 |
| Chromaprinter | finding doubles in the library |

Its [models](https://essentia.upf.edu/models.html) are CC BY-NC-SA.
Essentia's Slicer only cuts at given times, it does not find them.

## Key detection, sources

- Essentia's [KeyExtractor](https://essentia.upf.edu/reference/std_KeyExtractor.html) compares note shares with 24 profiles. Mesh uses `edma`, made from electronic music.
- [Faraldo's thesis](https://zenodo.org/records/1154586) on keys in electronic music: 85 % of the Beatport tracks are minor, about 5 % cannot be decided, and Phrygian and other modes are common. So 100 % cannot be reached: some tracks have no single key, and people disagree too.
- [Keysh](https://github.com/dmckean44/keysh): small network, by its author level with Mixed In Key 11 (78 % against 77 % right on GiantSteps+, Traktor 69 %). Weights CC BY-NC-SA.
- [KeyMyna](https://arxiv.org/abs/2604.10021) (2026): 72 % right, weighted 75.9, the best published result on GiantSteps, trained on only 1486 clips with a frozen general model.
- [S-KEY](https://arxiv.org/abs/2501.12907): learns without labels, weighted 72.1. Weights for research only.
- Nobody was found who uses separated stems for it. Tested here, it does not help.
- [Gebhardt et al.](https://doi.org/10.3390/app6050123): roughness between the partials of two tracks predicts what listeners like better than the key does. Needs no key at all.

## Structure, sources

- [SongFormer](https://github.com/ASLP-lab/SongFormer): best open model, labels for songs (verse, chorus), none for drops and build-ups.
- [All-In-One](https://github.com/mir-aidj/all-in-one): uses stems, MIT, also songs only.
- Levels per stem and bar plus the drop marker say more about electronic music than these labels.

## Generated and fitting stems, sources

- [Magenta RealTime 3](https://github.com/magenta/magenta-realtime/blob/main/MODEL-MRT3.md): listens to a track and adds bass, drums or other. Weights CC BY 4.0. Trained on 71 000 hours of stock music, mostly instrumental. Run here with [audio.cpp](https://github.com/0xShug0/audio.cpp). [mrt.cpp](https://github.com/betweentwomidnights/mrt.cpp) is a second port, by the author of our splitter engine.
- [LaDA-Band](https://arxiv.org/abs/2604.11052), HAFM, [AnyAccomp](https://arxiv.org/abs/2509.14052): new accompaniment for a vocal. Research systems, songs and not club music.
- [COCOLA](https://github.com/gladia-research-group/cocola): score for how well two stems belong together. Code MIT, no licence stated for the weights. Agreement with listeners r = 0.54.
- [Stem-JEPA](https://arxiv.org/abs/2408.02514): stem search, 33 % first hit, no weights published.
- [AutoMashup](https://arxiv.org/abs/2508.06516): general vectors (CLAP, MERT) say nothing about whether stems fit. So the MuQ-MuLan vector of Mesh is probably no help here either.
- [Huang et al.](https://arxiv.org/abs/2103.14208): a fitting model can be trained from separated stems alone, stems of one track are the positive examples. Tried on our 1118 tracks as a layer on COCOLA, small gain.
- [Tempo and key of mashups](https://researchportal.hkust.edu.hk/en/publications/ideal-tempo-and-pitch-for-two-source-mashups/) (first results): listeners prefer the vocal in its original key. So rather move the beat than the voice.

## Rejected

| | Why | Source |
|---|---|---|
| Groove or swing transfer | the drums are 1 ms from the grid, nothing to transfer | measured |
| Neural drum rhythm transfer | loses highs, old pattern stays audible | [Hockman and Drysdale](https://jhockman.github.io/assets/AES_AIMLA-LBD-Drums.pdf) |
| LarsNet (kick, snare, hats as stems) | weights non-commercial, and grid position does most of it | [LarsNet](https://github.com/polimi-ispl/larsnet) |
| Spectral crossfade per frequency | no listening test, stems do it better | [graph cuts](https://arxiv.org/abs/2301.13380) |
| Generation live on the Pi | 2.3 billion weights, a laptop RTX 5070 just keeps up | mrt.cpp |
| LiveBand | rated 2.6 of 5 by listeners | [paper](https://arxiv.org/abs/2606.03803) |
| Consonance instead of key for the whole suggestion list | needs every pair computed from audio, maybe later for the top 20 | Gebhardt |
