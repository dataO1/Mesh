# Audio pipeline audit

Written 2026-12-27 against `v0.9.13-rc.16` (commit `407a82e`). Nothing here
has been fixed. Each item is meant for discussion before any change.

Severity: **High** = audible on normal use or wrong output. **Medium** =
audible in specific situations or a reliability risk. **Low** = minor, or
quality headroom.

Line numbers are from `407a82e`. If they moved, go by function names.

## Summary

| Code | Area | Finding | Severity |
|---|---|---|---|
| M1 | Master | Clipper runs before the limiter, the reverse of the documented chain | High |
| M2 | Master | Default loudness target -9 LUFS plus density bias boosts tracks into the master chain | High |
| P1 | Playback | Loops are not sample-accurate inside a buffer: audio past the loop end plays every lap | High |
| P2 | Playback | Hot cues, beat jumps, seeks and sync snaps jump without a crossfade | High |
| S1 | Engine | DSP assumes 48 kHz while the engine runs at the device rate | High |
| R1 | Real time | Rayon thread pool used inside the audio callback | High |
| X1 | Mixer | Volume, master, cue and trim changes are not smoothed | Medium |
| X2 | Mixer | EQ coefficients switch instantly and swap filter types around 0 dB | Medium |
| X3 | Mixer | EQ is shelf/peak, not an isolator: "kill" does not kill | Medium |
| X4 | Mixer | DJ filter steps per buffer and switches in/out abruptly at the dead zone | Medium |
| X5 | Mixer | Cue/headphone bus has no limiter or clipper | Medium |
| X6 | Mixer | Channel fader is a linear-amplitude taper | Low |
| M3 | Master | Limiter is sample-peak, not true-peak, and attack reaches 99%, not 100% | Medium |
| M4 | Master | Safety clipper is not oversampled | Low |
| T1 | Timestretch | Every deck always runs through the time stretcher, also at 1:1 | Medium |
| T2 | Scratch | Scratch path skips stem effects and latency compensation | Medium |
| T3 | Scratch | No anti-aliasing when scratching faster than 1x, speed steps per buffer | Low |
| F1 | Effects | Multiband crossover with 3+ bands has no allpass compensation | Medium |
| F2 | Effects | Muted stems freeze their effects: tails stop, stale tails return on unmute | Low |
| F3 | Effects | Latency compensation delay changes jump without a fade | Low |
| F4 | Effects | Slicer switches slices without micro-fades | Low |
| D1 | Devices | Separate master and cue devices have no clock-drift compensation | Medium |
| D2 | Devices | Cue ring buffer drops the newest samples when full (comment says oldest) | Low |
| D3 | Devices | Audio callback takes a `std::sync::Mutex` | Low |
| D4 | Devices | No flush-to-zero / denormal protection | Low |
| C1 | Recording | Recordings are 16-bit, truncated, undithered, and drop audio when the ring is full | Medium |
| A1 | Analysis | Octave/triplet ambiguity is resolved only by the tempo range | Medium |
| A2 | Analysis | Grids are fixed-tempo; tracks with tempo changes get a compromise grid | Low |
| A3 | Analysis | ML mel input uses linear-interpolation resampling | Low |
| A4 | Analysis | Audio features are computed on every import and discarded | Low |
| A5 | Import | Stored FLAC files carry up to 4095 samples of silent padding | Low |
| G1 | Separation | Normal ignores `use_gpu: false` and fails on GPU out-of-memory at inference | Medium |
| G2 | Separation | High quality uses 7.4 GB of video memory on CUDA, the tooltip says about 6 GB | Low |

## Master chain

### M1 Clipper before the limiter (High)

`Mixer::process` (`engine/mixer.rs:619-625`): `master volume → clipper → limiter`.
The limiter's own docs (`engine/master_limiter.rs:1-5`) say `limiter → clipper`.

Effect: every over is hard-clipped by the clipper at -0.3 dBFS first,
without oversampling. The limiter then sees a signal that never exceeds its
threshold and does almost nothing. The transparent limiter is effectively
bypassed and all peak control is distortion.

Direction: swap the two calls. The clipper then only catches what the
limiter's 99% attack lets through (see M3).

### M2 Loudness target drives the master into limiting (High)

`LoudnessConfig::default` (`config/loudness.rs:45`) targets -9 LUFS, and
`raw_gain_db` (`:83`) multiplies every difference by `1 + 1/|target|`
(1.11 at -9). Gain is clamped to +12 / -24 dB.

Effect: since the import now normalises every track's peak to 0 dBFS, a
-14 LUFS track is boosted by 5.6 dB and peaks at +5.6 dBFS before the
fader. Two decks summed add up to another 6 dB. With M1 this goes straight
into the clipper. Even with M1 fixed, the limiter would be working hard on
ordinary mixes.

Direction: discuss the target (for example -14 to -12 LUFS with mixer
headroom), whether the density bias is still wanted, and a headroom stage
before the master (constant -6 dB pre-sum, made up at the master).

## Playback

### P1 Loops are not sample-accurate (High)

`Deck::process` reads `position + i` for the whole buffer
(`engine/deck.rs:1812`, `:1827`) and wraps only after the buffer
(`:1937`, `position = start + overshoot`).

Effect: when the loop end falls inside a buffer, the audio after the loop
end plays until the buffer ends, then playback continues at
`start + overshoot`, skipping the same amount at the loop start. Every lap
the listener hears up to one buffer (×stretch ratio) of the wrong audio
plus a jump. At 256 frames that is 5 ms per lap, at 1024 frames 21 ms.
There is also no crossfade at the seam.

Direction: wrap the read position inside the buffer loop, and add a short
(2-5 ms) equal-power crossfade at the seam.

### P2 Jumps without crossfades (High)

`seek` (`engine/deck.rs:956`), beat jumps (`:1187`, `:1220`), hot cues
(`:1289`, `:1297`), cue (`:906`, `:928`) and the post-jump phase sync in
`engine.rs` set `position` directly.

Effect: a step in the waveform at every jump, audible as a click,
especially on bass. The time stretcher smears it somewhat, but does not
remove it.

Direction: a short crossfade from the old to the new position (render both
for 3-5 ms), shared by every jump path.

## Engine

### S1 Fixed 48 kHz in the DSP, device rate in the engine (High)

The engine runs at the device rate (`AudioEngine::new_with_sample_rate`,
from JACK or CPAL, `audio/*_backend.rs`). Tracks and grids are converted to
that rate. But the DSP uses the constant `SAMPLE_RATE` (48000):

- EQ coefficients (`engine/mixer.rs:374`)
- SVF DJ filter (`effect/native/svf.rs:63`), native filter (`filter.rs:42`)
- multiband crossover (`effect/native/crossover.rs:64`)
- delay times (`effect/native/delay.rs:15`, `:164`)
- limiter lookahead and release (`engine/master_limiter.rs:91`, `:100`)
- clipper spacing (`engine/master_clipper.rs:66`)
- stem fade length (`engine/deck.rs:28-31`)

Effect: at 44.1 kHz (a common JACK and USB-interface rate) every filter
frequency, the EQ bands and the crossover points sit 8.8% low, and delays
are 8.8% long. CPAL falls back to the device's **maximum** rate when 48 kHz
is not supported (`cpal_backend.rs:513-526`), which can be 96 or 192 kHz:
then everything is off by a factor of 2-4.

Direction: pass the engine rate into every DSP block, or force 48 kHz and
resample at the device boundary.

## Real time

### R1 Rayon in the audio callback (High)

`Deck::process` (`engine/deck.rs:1781`), `Mixer::process`
(`engine/mixer.rs:571`) and `Multiband` (`effect/multiband.rs:1547`) use
`par_iter` on the global Rayon pool from the audio thread. The pool is
created in `mesh-player/src/main.rs:210` with 3 workers. Other code also
uses the global pool (`db/service.rs`, `export`, `mesh-player/src/loader`).

Effect: the audio thread waits for pool workers. Workers are not real-time
threads on desktop builds. Any other task queued on the global pool (a
loader, export or database job) delays the callback, and the audio thread
can steal and run that unrelated task itself. Both cause xruns that depend
on what else is running. On the embedded build the workers are configured
for RT, which reduces but does not remove this.

Direction: a dedicated audio pool (not the global one) with RT priority on
all builds, or a fixed set of RT worker threads with a lock-free barrier.
Check that no non-audio code uses the audio pool.

## Mixer

### X1 Gain changes are not smoothed (Medium)

Fader volume, master volume, cue volume, cue mix and trim are applied as
plain multipliers per buffer (`engine/mixer.rs:589`, `:619`, `:638`).

Effect: zipper noise on fast fader moves, worse with 7-bit MIDI (128
steps). Each buffer boundary is a step.

Direction: one-pole or linear per-sample ramps for every gain.

### X2 EQ coefficients jump (Medium)

`update_eq_coeffs` (`engine/mixer.rs:370-395`) recomputes coefficients when
a knob moves and applies them at the next buffer, keeping the old filter
state. Within ±0.1 dB it swaps to a passthrough biquad.

Effect: clicks and zipper noise on EQ moves, a small click when crossing
the centre detent.

Direction: interpolate coefficients (or crossfade two filters) per sample,
and stay on the shelf/peak filter at 0 dB instead of swapping types.

### X3 EQ is not an isolator (Medium)

Low shelf at 100 Hz, peak at 1 kHz with Q 0.7, high shelf at 10 kHz
(`engine/mixer.rs` EQ constants). Full cut is -60 dB of shelf or peak gain
(`eq_to_db`, `:355`).

Effect: a shelf at 100 Hz only reaches its full cut well below 100 Hz, so a
"low kill" leaves much of a kick's 60-150 Hz body. A -60 dB peak at 1 kHz
with Q 0.7 is a notch, not a mid-band kill. This differs from DJ mixers'
isolator EQs.

Direction: a 3-band isolator from LR4 crossovers (bands summed with gain),
with a true kill at the bottom of each knob.

### X4 DJ filter steps and switches (Medium)

The filter cutoff updates once per buffer (`engine/mixer.rs:411`). Within
the ±0.02 dead zone the filter is skipped entirely (`:407`) and its state is
kept.

Effect: audible stepping on slow sweeps at large buffer sizes, and a click
when the knob crosses into or out of the dead zone.

Direction: per-sample cutoff smoothing, and keep the filter running near
the centre with a crossfade to dry.

### X5 Headphone bus is unprotected (Medium)

The cue bus sums every cued deck at full weight and blends the master in
(`engine/mixer.rs:596-641`). It has no limiter or clipper.

Effect: with two or three decks cued, or after M2's boost, the headphone
output clips digitally.

Direction: a limiter (or at least the safety clipper) on the cue bus.

### X6 Linear fader taper (Low)

`SetVolume` passes the 0-1 fader value straight to the gain
(`mesh-player/src/domain/mod.rs:803`, `engine.rs:1294`).

Effect: most of the audible change happens in the bottom quarter of the
fader travel, which makes blends hard to control.

Direction: a dB-based taper (for example -60 dB to 0 dB, a curve like
`x^2` or `x^3`), possibly selectable.

### M3 Limiter is not true-peak (Medium)

`MasterLimiter` (`engine/master_limiter.rs:123-170`) detects sample peaks
only. The attack converges 99% within the lookahead.

Effect: inter-sample peaks above the threshold pass, and 1% of the overshoot
remains on every peak. DACs and lossy encoders after the output turn
inter-sample peaks into clipping.

Direction: 4x oversampled peak detection, and an attack that fully reaches
the target gain inside the lookahead.

### M4 Clipper not oversampled (Low)

`MasterClipper` (`engine/master_clipper.rs`) clips at the base rate.

Effect: aliasing when it acts. Minor once M1 is fixed and it only catches
residue.

## Timestretch and scratch

### T1 Stretcher always in the path (Medium)

`AudioEngine::process` (`engine/engine.rs:1457`) runs every loaded deck
through `TimeStretcher`, also when the tempo ratio is exactly 1 and there
is no key change.

Effect: a deck playing at its own tempo is never bit-transparent. A phase
vocoder at 1:1 still smears transients slightly and colours the sound. It
also adds latency to every deck.

Direction: bypass at 1:1 with no transpose, with a delay matching the
stretcher latency and a crossfade when switching.

### T2 Scratch skips effects and latency compensation (Medium)

The scratch branch of `Deck::process` (`engine/deck.rs:1641-1729`) reads the
stems and returns before the multiband effects and the latency compensator.

Effect: effects cut out while scratching and come back afterwards. Stems
with effect latency jump in time when scratching starts and stops.

Direction: run scratch audio through the same effect and compensation path.

### T3 Scratch aliasing (Low)

`process_scratch_stem` (`engine/scratch.rs:338`) resamples with cubic or
sinc interpolation at the scratch speed, but without low-pass filtering
above 1x. Speed is constant within a buffer.

Effect: aliasing on fast forward scratches, and stepped speed changes at
large buffer sizes.

## Effects

### F1 Crossover with 3+ bands does not sum flat (Medium)

`LinkwitzRileyCrossover::process` (`effect/native/crossover.rs:273`) splits
in a tree (split, then split the high part again) without allpass
compensation on the lower bands.

Effect: with 3 or more bands, the bands do not sum back to a flat response.
The low band misses the phase rotation of the higher crossover points, which
gives dips around the crossover frequencies even with no effects on any
band.

Direction: add an allpass at each higher crossover frequency to every lower
band (standard LR tree compensation).

### F2 Muted stems freeze their effects (Low)

`Deck::process` skips a muted, faded-out stem entirely (`engine/deck.rs:1792`),
including its multiband effects.

Effect: reverb and delay tails stop the moment the fade ends. On unmute the
effect resumes with the stale tail from the moment it was muted.

Direction: keep processing effects for a tail period after mute, or clear
effect state on unmute.

### F3 Latency changes jump (Low)

`DelayLine::set_delay` (`engine/latency.rs:19`) moves the read position
directly when an effect's latency changes.

Effect: a click when adding or removing an effect with latency.

### F4 Slicer without micro-fades (Low)

The slicer switches between slices without a crossfade
(`engine/slicer.rs:900`, by design). There is only a release fade before
muted steps.

Effect: clicks at slice boundaries that cut through a waveform. Most DJ
software applies a 1-3 ms micro-fade.

## Devices

### D1 Separate cue device drifts (Medium)

With separate master and cue devices, the master callback pushes cue
samples into a ring buffer that the cue device drains
(`audio/cpal_backend.rs:671-805`). There is no rate adaptation.

Effect: two devices never run at exactly the same clock. The buffer slowly
fills or empties, giving periodic dropouts or skips in the headphones.

Direction: adaptive resampling on the cue side, driven by ring buffer fill.

### D2 Ring buffer drops the newest samples (Low)

The comment says the oldest samples are dropped when the cue ring buffer is
full, but the code stops pushing, so the newest are dropped
(`cpal_backend.rs:723`).

### D3 Mutex in the audio callback (Low)

The CPAL callbacks lock a `std::sync::Mutex` around the callback state
(`cpal_backend.rs:579`, `:633`, `:692`). In dual-stream mode both device
callbacks take it.

Effect: priority inversion risk if anything else holds the lock.

### D4 No denormal protection (Low)

There is no flush-to-zero or denormals-are-zero setting on the audio
thread. Filters and reverbs decaying to silence can hit denormals, which
are very slow on x86 and cause CPU spikes after a track fades out.

## Recording

### C1 Recording quality and gaps (Medium)

`recording/writer.rs:36` writes 16-bit WAV, converting by truncation without
dither (`:161`). The audio callback stops pushing when the ring buffer is
full (`cpal_backend.rs:451`), and the writer polls every 1 ms.

Effect: truncation distortion on quiet passages. Gaps in the recording if
the USB write stalls longer than the ring buffer.

Direction: 24-bit or float WAV, a larger ring buffer, and counting dropped
samples so a gap is at least reported.

## Analysis and import

### A1 Octave and triplet ambiguity (Medium)

`fit_bpm_to_range` (`mesh-cue/src/analysis/bpm.rs`) accepts the detector's
tempo when it is inside the configured range. With a 100-200 range, DnB
tracks can come out at 116 (2/3 of 174). Two of 30 sampled tracks showed
this.

Direction: score the candidate tempos (×1, ×2, ×1.5, ×2/3) on the onsets and
attacks and choose the best, with the range as a tie-breaker.

### A2 Fixed-tempo grids (Low)

Grids have one tempo for the whole track. Tracks with tempo drift (live
recordings, old vinyl rips) get a compromise grid. Two of 30 sampled tracks
had attack spreads of 7-8 ms with both the old and the new grid.

### A3 ML mel resampling (Low)

`compute_mel_spectrogram` (`mesh-cue/src/ml_analysis/preprocessing.rs`)
converts to 24 kHz with a low-pass and linear interpolation. This is less
clean than the import's FFT resampler. It affects only the ML input.

### A4 Discarded audio features (Low)

`analyze_audio` computes 16 Essentia features on every import
(`mesh-cue/src/analysis/mod.rs`), but nothing stores them. This costs
analysis time.

### A5 FLAC padding (Low)

`export_stem_file` pads to a whole FLAC block (`mesh-cue/src/export.rs`,
flacenc workaround), so stored files are up to 4095 samples longer than the
track. The loader caps playback at the database duration, so this is not
audible. Other tools reading the files see the padding.

## Separation

### G1 Normal and the GPU (Medium)

Normal (htdemucs) always tries CUDA or DirectML first and ignores
`use_gpu: false`. It falls back to the CPU only when the GPU session cannot
be created, not when inference fails. A full GPU (another program holding
video memory) therefore fails the track instead of falling back.

### G2 High quality video memory (Low)

Measured 7.4 GB on an RTX 5090 with CUDA (arena growth limited). The
tooltip and docs say about 6 GB.

## Checked and fine

- Sample-rate conversion is sample-aligned (tests in `mesh-core`).
- Stretch input length accumulates the fractional part, so decks do not
  drift against each other (`engine/deck.rs:1738`).
- Loop overshoot is preserved, so loop length does not drift (P1 is about
  content, not length).
- Stem mute uses a 50 ms ramp.
- Per-stem latency compensation aligns stems with different effect latency.
- Import gain, loudness and grid accuracy are covered by the end-to-end
  tests in `crates/mesh-cue/tests/`.
