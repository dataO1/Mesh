# Mesh: playback quality (master chain, loops, jumps, sample rate, time stretching)

Implementation spec. Written against `origin/splitter-pipelines` at commit `84d1f9f` (v0.9.13-rc.16 plus the audit). It covers audit items M1, M2, P1, P2, S1, T2 and part of R1. The file itself is `documents/audio-pipeline-audit.md`; section 9 corrects a few of its statements.

- Statements about Mesh come from reading the source. Nothing was built or run inside Mesh.
- "Measured" means tested outside Mesh, on an x86 server, with a prototype or with the same stretcher library (signalsmith-stretch 0.1.3) that Mesh uses.
- If line numbers have moved, go by function names.

## 1. Status

| Section | Topic | Status |
|---|---|---|
| 2 | Limiter and safety clipper | Agreed |
| 3 | Loudness targets | Agreed |
| 4 | Exact loops, crossfaded jumps | Agreed |
| 5 | Sample rates | Agreed |
| 6 | Audio threads | Agreed: small fix only |
| 7 | Time stretching without the delay | Agreed: build order B, test on the Orange Pi, fall back to A if it is too slow |
| 7.6 | Effects play out | Agreed |
| 8 | Bugs found on the way | To be fixed with this work |
| 9 | Other findings | For information, not part of this work |

## 2. Master chain

New order in `Mixer::process`: `master volume -> limiter -> safety clipper -> output`.

### 2.1 Limiter

Replaces the algorithm in `master_limiter.rs`. All levels are gain reduction in dB, 0 or higher.

1. `need = max(0, 20*log10(peak / ceiling))`, where `peak` is the larger of |L| and |R|. One gain for both channels. No true-peak detection and no oversampling.
2. **Hold:** `held` = highest `need` in a sliding window of `W + H` samples.
3. **Slow stage:** `slow` follows `held` with a one-pole filter. 100 ms when rising, 1000 ms when falling.
4. **Fast stage:** `rest = max(0, held - slow)`; `fast = max(rest, fast * r)` with a 60 ms release.
5. **Smoothing:** `slow + fast` goes through three box filters in a row, with lengths of about 1/2, 1/3 and 1/6 of the lookahead. Their combined length is `W = n1 + n2 + n3 - 2`.
6. Delay the audio by `W - 1` samples and apply `10^(-smoothed/20)`.

| Parameter | Value |
|---|---|
| Ceiling | -1.0 dBFS |
| Lookahead | 5 ms (240 samples) |
| Hold `H` | 20 ms (30 ms scored slightly better, tune by ear) |

Because the window in step 2 is longer than the smoothing, the reduction is always complete when a peak arrives. The output cannot pass the ceiling, apart from rounding. Below the ceiling the audio is only delayed.

Use a running maximum (monotonic queue in a fixed array) for step 2. No allocation in the callback.

Measured, pairs of the user's tracks pushed 3 dB over, averaged. "Possibly audible" is the share of time in which a simple masking model finds distortion above the hearing threshold:

| Chain | Possibly audible |
|---|---|
| Today | 71% |
| Order swapped, old limiter | 46% |
| New, one release stage | 42% |
| New, two stages, 10 ms hold, slow stage 30/400 ms | 10% |
| New, values above | 5% |

True-peak detection did not improve transparency (11% against 10%). Without it, peaks between samples reached about +0.6 dB above full scale with a -0.3 dB ceiling. That is the reason for -1.0 dB.

**Listen for:** pumping after loud hits. The model counts a slow level change as level, not as distortion, so it cannot show this.

### 2.2 Safety clipper

Replace it with a plain clamp at 0 dBFS. It should never act. `clip_indicator` is currently driven by the clipper and would stay dark, so drive it from the limiter instead (suggestion: lit when it reduces by more than 1 dB).

## 3. Loudness targets

- `TARGET_LUFS_OPTIONS` in `mesh-player/src/ui/settings.rs`: `[-9, -12, -15]`. Default -12 in `LoudnessConfig::default`.
- Remove the density correction: `gain_db = target - track_lufs`. The clamps stay.
- Saved values: -6 becomes -9; -14 and -16 become -15. A saved -9 stays, because an old default cannot be told apart from a choice.
- `lufs_to_index` falls back to index 0 for unknown values. Change the fallback to the default's index, and update names, tests and doc comments.

Measured on the user's four tracks, loudest minute, two tracks summed at full volume:

| Target | Highest peak of any pair |
|---|---|
| -9, no correction | +2.9 dBFS |
| -12, no correction | -0.1 dBFS |
| -14, no correction | -2.1 dBFS |

## 4. Loops and jumps

### 4.1 Loops

**Cause:** `Deck::process` reads `position + i` for the whole buffer and only afterwards checks `position >= loop end`. It plays past the end and skips as much of the start. Calculated average: 2.7 ms per lap at 256 frames, 10.6 ms at 1024.

**Fix:** split the read into segments at the loop end and continue at the loop start, as often as needed (a loop can be shorter than one buffer). One function produces the segments. Normal stems, linked stems and the slicer all use it.

**Seam:** crossfade 5 ms, at most a quarter of the loop. The fade ends exactly at the seam: `[end - N, end)` fades out while `[start - N, start)` fades in. The loop's first kick stays untouched.

### 4.2 Jumps

These places set `position` directly: `seek`, `cue_press`, `cue_release`, `beat_jump_forward`, `beat_jump_backward`, `hot_cue_press`, `hot_cue_release`, slip return in `toggle_loop`, `apply_prepared_track`, `unload_track`, and end of track. Phase sync goes through `seek`.

- Route all of them through one function. Several jumps in the same callback (hot cue plus sync correction) count as one.
- Old position fades out over 5 ms, new position fades in over 1 ms, raised-cosine curves.
- Pause fades the deck's audio out over 5 ms instead of cutting. Effects play out (7.6). Switching a linked stem uses the same crossfade.
- The slicer keeps its hard cuts between slices. They are intentional.

Measured with a full-scale 50 Hz tone: the click (peak above 2 kHz) drops from -9 dBFS to -50 dBFS. The stretcher does not hide clicks.

## 5. Sample rates

### 5.1 Full picture

| Stage | Rate | State |
|---|---|---|
| Separation (both splitters) | 44.1 kHz | Correct |
| Stored stems | 48 kHz, 16-bit | Correct, converted once |
| BPM, key, loudness, beats, features | 44.1 kHz mono copy | Correct |
| ML tags | 24 kHz mono copy | Correct |
| Beat grid, cues, loops, drop marker | 48 kHz sample positions | Correct |
| mesh-player and mesh-cue output | 48 kHz requested; JACK decides on Linux | Correct while the output really runs at 48 kHz |

On the user's setup everything after import is 48 kHz and nothing is resampled in playback.

### 5.2 Bug on every setup

`query_opener_suggestions` in `mesh-core/src/suggestions/query.rs` computes `drop_sample as f32 / 44100.0`. Drop markers are 48 kHz positions, so intros count as 8.8% too long. Use `SAMPLE_RATE`.

### 5.3 Only when the output is not 48 kHz

The engine then runs at the device rate, but EQ, filters, crossover, delay, limiter, stem fades, CLAP and Pd effects, waveforms, LED timing and the mesh-cue loader all assume 48 kHz. In mesh-cue tracks would play at the wrong speed.

**Rule: the engine always runs at 48 kHz.** Convert only at the output, in the JACK and CPAL backends:

- Output at 48 kHz: no converter in the path, bit-identical to today.
- Other rates: one converter per output after the engine, using rubato, allocated before the stream starts. Its delay counts towards `output_latency_samples`.
- `new_with_sample_rate`, `set_sample_rate` and similar parameters can then go. `SAMPLE_RATE` is the only rate inside Mesh.
- A separate headphone device can later use the same converter with a slowly adjusted ratio against clock drift (audit D1). Not part of this work.

## 6. Audio threads

There are no dropouts on the device, so only this:

- Embedded build: pin the audio callback thread to core 0 on its first call. `documents/embedded-rt-audio-optimizations.md` plans this, but no code or configuration does it. The main thread pins itself to core 4 before it starts audio, and new threads inherit that, so the callback probably runs on core 4 with the UI. Check first:

```sh
for t in /proc/$(pgrep -x mesh-player)/task/*; do
  echo "$(cat $t/comm) $(grep Cpus_allowed_list $t/status)"
done
```

- Nothing for mesh-cue. The Rayon pool stays unless section 7 needs a change.

## 7. Time stretching without the delay

### 7.1 Today

```text
read (loops, slicer, linked stems) -> effects -> mute/solo -> latency compensation
  -> sum of 4 stems -> loudness gain -> STRETCH -> EQ, filter, fader -> master
```

The stretcher delays everything before it by 120 ms: jumps, loops, slicer presses, linked-stem switches, stem mutes and effect knobs. EQ, filter and faders come after it and react at once.

### 7.2 Reading ahead

The tracks are in memory, so the reader can run ahead of what is heard. Two positions per deck:

- **Heard position:** what comes out of the stretcher now. Used for display, cues, loop in/out, snapping, phase sync, slip and slicer presses.
- **Read position:** 120 ms ahead on the same timeline, including loop wraps.

Take the distance from the library's reported latencies, never from a constant. It is 120 ms today and 150 ms with the split setting from 7.8.

Derive the heard position from what was really fed in: read position, minus the input latency, minus the input consumed during the last output latency. This stays correct while the tempo changes.

After an unforeseen change, a **second stretcher is filled** at the new heard position `P` (`IL`, `OL` = input and output latency, `r` = stretch ratio):

1. `reset`, then `seek` with the input that ends at `P + IL` (at least one block plus one interval, 7200 samples).
2. `process` with the next `OL * r` input samples, and discard the `OL` output samples.
3. The next output is exactly `P`. Crossfade as in 4.2.

Measured at ratios 1.00, 1.03 and 0.97: the new position is heard 0.0 ms after the press, against 119 to 121 ms today.

### 7.3 The two orders

**A, keep the order (fallback).** Jumps, loops and slicer react at once. Effects sit before the stretcher, so they stay 120 ms late. They would also have to process 120 ms of extra audio at every jump, and their echoes would be computed twice.

**B, stretch the stems first (build this):**

```text
read (loops, slicer, linked stems) -> STRETCH 4 stems together -> mute/solo -> effects
  -> latency compensation -> sum -> loudness gain -> EQ, filter, fader -> master
```

One stretcher instance with 8 channels per deck, so the stems keep their timing to each other. Effects never see the refill. They just keep running, and echoes carry on across jumps. Mute and solo move in front of the effects so that echoes play out (7.6).

### 7.4 Does B break anything?

| Part | Result | What it needs |
|---|---|---|
| Loops | Works | Loop wraps are known in advance and need no refill. Switching a loop on or off, or changing its length, refills if the read position has already gone the wrong way. Loops shorter than 120 ms wrap several times ahead |
| Hot cues, beat jumps, cue, seek | Works | Refill plus crossfade |
| Beat slicer | Works, **stays before the stretcher** in both orders | See 7.5 |
| Linked stems | Works | They are already matched to the host track's own tempo. Their gain moves to the reader |
| Beat matching | Works, and gets more exact | See section 8 |
| Tempo changes | Works | Ratio is set as today |
| Key match | Works | Effects now receive the shifted audio. An echo no longer changes key with the track |
| Effects | Works | Fixed block size instead of one that varies with tempo. No effect receives tempo from Mesh today, so nothing loses sync |
| Delay times | Slight change | 500 ms is really 500 ms. Today it is stretched with the track |
| Stem mute and solo | Works | Now before the effects. All four stems are always stretched, also muted ones. Reacts at once, plus the latency of that stem's effects, if any |
| Effect latency compensation | Works, and gets more exact | All values are then in output samples |
| Scratching | Changes | Goes around the stretcher and into mute and effects like normal audio, with a 5 ms crossfade at start and end. While scratching, the stretcher is refilled at the release position. No key shift during the scratch. Fixes audit T2 |
| Pause | Changes | Today effects freeze and old echoes return on play. Now they play out (7.6) |
| Track still loading | Works | The reader needs its data 120 ms earlier. Hot-cue regions load 32 beats around each cue, which covers it |
| Unload, load, end of track | Works | End of track counts by the heard position |
| EQ, faders, headphones, recording | Unchanged | They come after the stretcher in both orders |
| mesh-cue | Same engine, one deck | Same code |

No reason was found in the code that B cannot work. The one real risk is computing power.

### 7.5 Beat slicer in detail

`SlicerState::process` changes its own state while it reads: pending start, window, one-shot, last beat. With reading ahead and refills, the same position is read more than once, so this has to be separated:

- **Reading** becomes a function of position and a fixed pattern state. It changes nothing.
- **Pending start** becomes a position ("active from beat X"), computed from the heard position at the press. If the read position is already past it, refill.
- **One-shot** (shift + pad) stores start and end position: from the heard position of the press to the end of that slot. Before the start, the old content plays, also during a refill.
- **Pattern changes** refill, so the new pattern is heard at once.
- The UI's current slice comes from the heard position.
- The window copy (`buffer_cache`, up to 16 bars, copied in the audio thread) is not needed. The track is in memory; read from it directly.

### 7.6 Effects play out

**Rule:** an effect that still sounds is never cut because its input stops. The deck's fader, EQ and filter come after the effects and still act on the echoes, as today.

Today: pausing skips the effects, so they freeze and the old echo returns on play. Mute comes after the effects, so it cuts echoes too. Bypassing an effect stops it at once. Swapping a preset deletes the old effects at once, in the audio thread.

| Action | New behaviour |
|---|---|
| Pause, end of track, unload | Input fades to silence, effects keep running |
| Mute, solo | The 50 ms stem fade is applied to the effects' input |
| Jump, loop, slicer, linked-stem switch, scratch | Effects keep running |
| Load another track | Old echoes play out over the new track. Do not reset the effects |
| Bypass one effect | Output becomes `input + effect(silence)`, with a 5 ms crossfade on the effect's input. Keep the existing latency handling. Echoes play out, filters and distortion simply stop |
| Swap a preset | The old chain moves to a "playing out" slot (one per stem), gets silence and is added to the new chain's output. When silent, or when the next swap comes (20 ms fade), it goes to the existing garbage collector instead of being dropped in the audio thread |

**Saving CPU:** a chain without input goes to sleep when its output has stayed below -80 dBFS for one second. It wakes up when input returns. Call `reset` when it falls asleep, so no old sound comes back.

**Endless sound:** some effects never go quiet, such as a delay at full feedback or a neural effect that makes noise from silence. After 30 s without input, fade the chain out over 1 s and put it to sleep. One constant, easy to change.

An empty deck must therefore still run its effects until they sleep. `Deck::process` currently returns early without a track or when stopped.

### 7.7 Sound

Measured on 15 s of stems (BS-Roformer SW) from each of the four tracks, at ratios 1.03 and 0.97. Spectral error against the original, lower is better:

| Case | Today | B, 8 channels together | B, stems separately |
|---|---|---|---|
| Full mix | 4.97 to 5.56 dB | 4.76 to 5.38 dB | 4.88 to 5.81 dB |
| Drums muted | 4.66 to 5.15 dB | 4.88 to 5.32 dB | 4.67 to 5.32 dB |
| Drums only | 4.53 to 5.21 dB | 4.85 to 5.43 dB | 4.53 to 5.21 dB |

Together is about 0.2 dB better on the full mix and 0.1 to 0.3 dB worse on single stems. These differences are small. Confirm by ear. At ratio 1.00, 8 channels together differ from the original by -69 dB, so no bypass is needed at 1:1 (audit T1).

### 7.8 Computing power

| Per deck, on the x86 server | 2 channels | 8 channels | 8 channels, split |
|---|---|---|---|
| Average | 0.9% of a core | 3.1% | 3.1% |
| Longest callback | 0.3 ms | 1.0 ms | 0.25 ms |
| Refill | 0.5 ms | 1.7 ms | not measured |

"Split" is the library's `splitComputation`, which spreads the work evenly. It adds 30 ms of latency, which reading ahead covers. The Rust crate does not expose it, so its wrapper needs a small addition.

The repo's document estimates (not measured) 300 to 600 us per deck for today's stretcher on an A55 core. Times 3.5, with a budget of 5330 us per buffer:

| Four decks | Estimate |
|---|---|
| Today, one after another | 1200 to 2400 us |
| B, one after another as now | 4200 to 8400 us, **does not fit** |
| B, one deck per core, split | 1050 to 2100 us, plus effects |

So B needs the decks processed in parallel, and refills must not run in the audio callback:

- A helper thread on the fast cores (4 to 7) fills the second stretcher and hands it over. The callback only crossfades.
- The fill is computed for the position that will be heard at the swap, so timing stays exact even if the swap comes a few buffers after the press.
- A newer press replaces an unfinished fill.
- A stopped deck keeps a filled stretcher ready at its position, so play starts at once.

### 7.9 Test on the device, and fallback A

Build B directly and test it on the Orange Pi. Keep the pieces separate (reader with two positions, stretcher stage, effects stage), so that going back to A only moves the stretcher stage.

**Load test:** four decks playing at different tempos, moderate effects on every stem, then jumps, short loops and slicer presses on several decks at once, for 10 minutes with the UI running.

**B stays if** there are no dropouts and the longest callback stays under 4 ms of the 5.33 ms. Log the longest callback and the longest refill (through atomics, no logging in the callback).

**If B is too slow,** try in this order:

1. The library's cheaper preset (100 ms blocks instead of 120 ms). The sound has to be checked by ear.
2. Fallback A.

**Fallback A in detail:**

- Order: read, mute/solo, effects, compensation, sum, stretch.
- Jumps, loops, slicer presses, linked-stem switches and mutes refill the stretcher and are heard at once, as long as no effect is active on the deck.
- With active effects, effects cannot be refilled without computing 120 ms again. Such decks behave as today: changes are heard 120 ms late, with the crossfade from 4.2.
- Effect knobs stay 120 ms late.
- Effects still play out (7.6): the silent input keeps running through effects and stretcher.
- The fixes in section 8 stay. 8.2 and 8.3 then use the heard position in the same way.

## 8. Bugs found on the way

These exist today and are independent of A or B.

### 8.1 Phase sync ignores the tempo difference

`phase_locked_position` takes the master's distance from its beat in samples and adds the same number to the other deck. At different track tempos the same number of samples is a different part of a beat. The error is zero when a deck starts exactly on the beat and largest half a beat away, and it stays until the next sync.

Fix: `offset_slave = offset_master * samples_per_beat_slave / samples_per_beat_master`.

### 8.2 The stretcher's delay depends on the tempo

Phase sync compares read positions, but the part that is heard lags behind by a time that depends on each deck's ratio. Comparing heard positions (7.2) removes this.

Calculated, global tempo 174, largest possible error:

| Track tempos | 8.1 | 8.2 |
|---|---|---|
| 174 and 172 | 2.0 ms | 0.7 ms |
| 174 and 170 | 4.0 ms | 1.4 ms |
| 174 and 160 | 14 ms | 4.8 ms |
| 174 and 140 | 34 ms | 11.7 ms |

8.2 matches the measured 118.8 ms and 121.2 ms at ratios 1.03 and 0.97.

### 8.3 The deck position is 120 ms ahead of the sound

Display, cue setting, loop in/out and beat selection use the read position. `phase_locked_position` subtracts the output latency, but not the stretcher. At 174 BPM a beat lasts 345 ms, so a press more than about 50 ms after the heard beat can snap to the next one. The heard position from 7.2 fixes this.

### 8.4 Gaps in linked stems with a different tempo

`pre_stretch_parallel` cuts tracks of more than about 83 s into up to 8 segments, stretches each with a fresh stretcher and joins the results. Every segment starts with the stretcher's 140 ms delay as silence, and its last 140 ms are lost.

Measured with the same steps and a steady tone: **135 ms of silence at the joint**. A 5-minute track gets 7 segments, so 6 gaps. It only happens when the two tracks' tempos differ by 0.1% or more.

Fix: start each segment with the fill from 7.2, using real audio from before the segment, so that output sample 0 is the segment's first sample. The delay then disappears, and `stretcher_latency` must no longer be added to the drop marker.

### 8.5 Effect latency is compensated in the wrong unit

The compensator runs before the stretcher, so its delays are counted in track samples, which last a different time on each deck. An effect latency of 2048 samples puts two decks at ratios 1.00 and 1.03 about 1.2 ms apart (calculated). Order B fixes this. In fallback A, multiply each deck's compensation by its ratio.

### 8.6 The slicer window drifts from the beat grid

`update_buffer_window` cuts `samples_per_beat * 4.0` down to a whole number and multiplies it by the bar number. At 174 BPM the window is 3.7 ms early after 200 bars (calculated). Compute the bar start in f64 and round at the end, or take it from the beat grid. The slice borders inside the window need the same.

### 8.7 Logging in the audio thread

`process_commands`, `load_track_fast`, the slicer and `update_gain` call `log::info!` and `log::debug!` inside the callback. This can block. Remove them, or pass values out through atomics.

## 9. Other findings

Not part of this work, listed so they are not lost.

- **EQ knobs are very steep.** `eq_to_db` runs in a straight line from 0 dB in the middle to -60 dB at the bottom. Halfway down is already -30 dB.
- **Rayon in the callback.** The audio thread is not part of the pool, so on every parallel call it sleeps until the workers are done. B needs a rework here anyway: a small fixed set of audio threads, one deck each, with the callback thread taking a deck itself.
- **Second sound output on the device.** `nix/embedded/audio.nix` sets `resample.quality = 0`, the lowest. PipeWire adapts the rate of every output that does not lead the clock, so the PCM5102A would go through this converter. The kiosk script only connects the ES8388 today. Before using the PCM5102A, check whether both chips share a clock (then set the same `clock.name`), otherwise raise the quality to at least the default of 4. Not tested.
- **High quality separation tooltip.** It says about 6 GB, the audit measured 7.4 GB (audit G2).

Corrections to the audit:

- M2: the import does not raise tracks to 0 dBFS. It only turns down tracks that would clip.
- R1: export has its own thread pool. The database job on the shared pool only runs in mesh-cue. The audio thread cannot pick up foreign jobs, because it is not part of the pool.
- T1: at ratio 1.00 the stretcher is practically transparent (-69 dB difference, measured), so no bypass is needed.
- S1: it has no effect while the output runs at 48 kHz.

## 10. Tests

- **Limiter:** never above the ceiling with noise, steps and 50 Hz at +12 dB; bit-identical apart from the delay below the ceiling.
- **Loops:** a track whose sample values encode their position; every lap has the exact length at buffer sizes 64, 256 and 1024, for normal and linked stems and the slicer, also with a loop shorter than a buffer.
- **Jumps:** a tone at every jump type; peak above 2 kHz stays under -45 dBFS.
- **Rates:** engine at 48 kHz with a 44.1 kHz output; pitch and tempo unchanged; no converter at 48 kHz.
- **Phase sync:** click tracks at 174, 170 and 140 BPM, started at many points within the beat, clicks within 0.1 ms.
- **Reading ahead:** press to sound for each control; heard position against the real output during tempo changes.
- **Slicer:** the same position read twice gives the same samples.
- **Effects:** an impulse into a long echo, then each action from 7.6; the echo continues without a step, does not return after sleep, and a chain that never goes quiet sleeps after the limit.
- **Slicer window:** after 200 bars the window start is within one sample of the beat grid.
- **Linked stem:** a steady tone of 5 minutes at a different tempo has no gaps; the drop marker stays aligned.

## 11. Order of work

1. Sections 2, 3 and 5.2: small and independent.
2. Sections 8.1, 8.4, 8.6 and 8.7: bug fixes, independent of the rest.
3. Section 4: one read function and one jump function. Section 7 builds on both.
4. Section 5.3 and the pinning from section 6.
5. Section 7.2 and the slicer change (7.5).
6. Order B (7.3), effects play out (7.6), parallel decks and the helper thread (7.8).
7. Load test on the Orange Pi (7.9). Keep B or switch to A.

## 12. Decisions by the user

| Topic | Decision |
|---|---|
| True peak | Off |
| Loudness options | -9, -12 (default), -15 |
| Effects | Play out in general: reverb, echoes and so on |
| Scratching and key match | Hardly used. No key shift while scratching is fine; keep the code clean |
| Order | B first. A if B does not work on the device |

Chosen here, not discussed, easy to change: hold and release times of the limiter, 5 ms and 1 ms fades, 30 s limit and -80 dBFS sleep level for effects, old echoes playing over a newly loaded track.
