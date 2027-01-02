# FX Developer Guide

How to write a native effect for Mesh, and the DSP background of the existing
ones. To build chains out of effects, read [effects.md](effects.md).

## 1. How audio runs

```
chain file ──► loader thread builds a Rack ──► queue ──► audio thread
                                                         │
deck mode:    stems of a deck ─► Rack ─► EQ, filter, fader ─► master / cue
global mode:  stems of all decks after EQ, filter, fader ─► Rack (master)
              the same for the cue bus                   ─► Rack (cue copy)
```

| Place | Content |
|-------|---------|
| `crates/mesh-core/src/fx/effects/` | One file per effect: parameters, sound, picture, tests |
| `fx/dsp.rs` | Building blocks: delay lines, filters, oversampling, modulation |
| `fx/param.rs` | Parameter descriptions, units, beat lengths |
| `fx/chain.rs` | Chain files: reading, checking, writing |
| `fx/rack.rs` | Running chains: bands, smoothing, dry/wet, knob, tails |
| `fx/host.rs`, `fx/loader.rs` | Replacing racks while audio plays |
| `fx/assets.rs` | Filter tables and impulse responses |
| `fx/analyse.rs`, `src/bin/mesh_fx.rs` | Measurements and the command line tool |

The rack does these things for every effect. Do not do them again:

- It calls `process` with at most `TICK` = 32 frames, 1500 times per second.
- Numbers in `p` are in real units and already smoothed (12 ms). Times are in
  beats. Choices are the index of the option.
- It mixes dry and wet, unless the effect declares `Mix::Own`.
- It stops calling an effect whose mix is 0, and resets it.
- Denormal numbers are flushed to zero while it runs.

## 2. Add an effect

Create `fx/effects/wobble.rs`:

```rust
//! Moves the level up and down

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::time("rate", "Rate", 0.5, "Length of one cycle"),
    Spec::number("depth", "Depth", "", Linear, (0.0, 1.0), 0.8, "How far the level drops"),
];

pub static KIND: EffectKind = EffectKind {
    key: "wobble",            // name in chain files, never change it later
    name: "Wobble",
    group: "Modulation",
    help: "Level moves with the beat",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Wobble::default()),
    picture: |i| Picture::Cycle {
        left: (0..=96).map(|n| level(n as f32 / 96.0, i.p[1])).collect(),
        right: Vec::new(),
        now: i.m[0],
    },
};

#[derive(Default)]
struct Wobble {
    phase: BeatPhase,
}

fn level(phase: f32, depth: f32) -> f32 {
    1.0 - depth * (0.5 - 0.5 * wave(0, phase))
}

impl Effect for Wobble {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[rate, depth] = p else { return };
        let (start, per_frame) = self.phase.advance(ctx, rate, audio.len());
        for (i, s) in audio.iter_mut().enumerate() {
            *s = *s * level(start + per_frame * i as f32, depth);
        }
    }

    fn reset(&mut self) {}

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.phase.now();
    }
}
```

Then add `mod wobble;` and `&wobble::KIND` to `ALL` in `effects/mod.rs`. Chain
files, the editor, the knob and `mesh-fx` know it from there.

### Rules for the audio thread

1. No allocation, lock, file access, logging or `panic` in `process`, `reset`
   and `meters`. Allocate in `create`, for the longest setting.
2. No added delay. An effect that needs lookahead does not fit in a DJ mixer.
   Only external plugins report a latency.
3. Feedback loops contain `soft_limit`, or a proof that their gain is below 1.
4. `reset` forgets all audio. Nothing of the last use may come back.
5. Coefficients that need `tan`, `powf` or `sin` are computed once per call,
   not per frame. Use `Ramp` for what would click in steps of 32 frames.
6. Read positions of delay lines never jump. Glide, or crossfade two readers.

### Parameters

- `Log` for frequencies and times in ms, `Linear` for dB, ratios and amounts,
  `Signed` for values that need fine steps around zero.
- Something that follows the music is a `Spec::time`. Its default is a multiple
  of the chain's beat length.
- The envelope follower can move every number, several times per second. Smooth values
  over a few milliseconds that click when they jump (see `center` in the phaser).
- `Spec::choice` and `Spec::asset` cannot follow the knob. Split a choice
  into a number if people will want to move it.
- The help text says what one hears, not how it works.

### Dry and wet

| `Mix` | Use it when |
|-------|-------------|
| `Cross` | The wet signal replaces the dry one (filters, dynamics) or is added in phase (flanger) |
| `Add` | Repeats or a tail are added. The dry signal stays at full level up to 0.5 |
| `Own` | The wet path shifts phase, for example through oversampling or all-pass filters (saturator, phaser). Send the dry signal through the same path, `ctx.mix` holds the value |

### Picture

The picture function computes what the editor draws from the same formulas as
the sound. Use the parameter values `i.p` and the numbers from `meters` in
`i.m`, which are all zero while nothing plays. Variants are in `fx/picture.rs`.

### Tests

`effects::testing::Rig` runs one effect at 120 BPM. Two tests cover every
effect in `ALL`: extreme values stay finite and bounded, and the picture can be
drawn. Write one that measures what the effect promises: the decay time of a
reverb, the frequency of a notch, the level of an alias.

```bash
cargo test -p mesh-core --no-default-features --lib fx::
mesh-fx list wobble
mesh-fx analyse my-chain.yaml      # renders, measures, draws spectrograms
```

Measure levels with the RMS value. The highest sample of an 18 kHz sine at
48 kHz can be 0.7 dB below its real peak.

### CPU budget

`mesh-fx analyse` prints `cpu_percent`, the share of one core of the computer it
runs on. Measured in the release build on a desktop processor, for one instance:

| Effect | % | Effect | % |
|--------|--:|--------|--:|
| reverb | 0.90 | echo | 0.18 |
| saturator | 0.41 | barberpole | 0.16 |
| convolution | 0.40 | flanger | 0.12 |
| multiband | 0.38 | transient | 0.12 |
| filter_table | 0.34 | compressor | 0.08 |
| grain | 0.24 | tremolo | 0.07 |
| phaser, 6 notches | 0.24 | riser | 0.07 |
| phaser, 48 notches | 1.1 | reverb with `climb` | 2.5 |
| shepard | 0.24 | filter | 0.06 |
| clipper | 0.22 | eq, bitcrush, utility | 0.05 |

In global mode all of this runs twice when the cue bus is in use.

## 3. DSP notes

### Delay lines

Read between two samples with at least cubic interpolation. Linear
interpolation is a low-pass filter that moves with the delay, which dulls
every repeat. `Delay::read_smooth` uses 4-point Hermite. All-pass
interpolation keeps the level but rings when the delay changes [1].

Two ways to change a time: glide the read position (pitch bends, tape) or
crossfade to a second reader (no pitch change). The echo offers both.

### Filters

`Svf` is a trapezoidal state variable filter. It stays stable while its cutoff
moves and is exact at low frequencies, where direct-form biquads in 32 bit are
noisy. `Crossover` uses Linkwitz-Riley filters of 24 dB per octave. Bands below
a split go through an all-pass of the splits above, otherwise three or more
bands do not add up flat.

### Phaser

Each pair of first-order, or each second-order, all-pass makes one notch where
the phase has turned by 180° [2]. Second-order stages give control over the
place and width of each notch. The dry signal must be mixed in at the same
level: a mix of 0.5 gives the deepest notches. Notches spaced in octaves sound
even. Feedback sharpens the peaks between them.

### Distortion

A nonlinear curve makes harmonics. Those above half the sample rate fold back to
frequencies that have nothing to do with the note. Running the curve at a higher
rate moves the limit up, a filter then removes what cannot be kept [3].
`Oversampler` works at 192 kHz with polyphase all-pass half-band filters: cheap
and without a block delay, but they shift phase near 20 kHz. That is why the
saturator is `Mix::Own`. Antiderivative anti-aliasing is an alternative for
simple curves [4].

Limit: a hard clip driven by 24 dB still leaves its 41st harmonic, 38 dB below the
third for a 5 kHz tone. Music has little energy there.

An uneven curve adds a constant offset, so a 5 Hz high-pass follows.

### Reverb

`reverb` is a feedback delay network [5]: diffusion, then 16 delay lines whose
outputs feed all inputs through an orthogonal matrix (Hadamard). Orthogonal means
that the matrix loses no energy, so the decay time is set only by the gain of
each line: `g = 10^(-3 · length / decay)`.

- A tail of T seconds needs about 0.15 · T resonances per Hz. Fewer are heard
  as ringing. The number per Hz equals the length of all lines in seconds.
- Lengths have no common factors, or echoes line up.
- Slow movement of the lengths blurs single resonances. Lines move against each
  other so that no pitch wobble remains.
- Damping is one low-pass per line, with its gain at 0 Hz set to `g`.

`climb` feeds the tail back to the input through a pitch shifter. The shifted sound is
only heard after another trip through the hall, and in octaves it stays in tune with
the track. A shifter with fading readers in a delay line is heard as grain on a tail, so
`Shifter` (`fx/shift.rs`) moves the peaks of a spectrum (Laroche and Dolson 1999). It smears attacks
over 85 ms, which a tail hides and a drum does not.

`convolution` splits the impulse response [6]: the first part is computed
directly, without delay, longer parts with FFT blocks that grow along the
response. The work of the large blocks is spread over time, so no buffer takes
much longer than others.

### Frequency shifter and barber pole

A shifter needs the signal twice, 90° apart. `Hilbert` does that with two chains
of all-pass filters [7]. Multiplied by a rotating sine and cosine, one sideband
cancels and all frequencies move by the same number of Hz. In a feedback loop
with a short delay the comb rises or falls endlessly [8].

### Grains

Short pieces of the recorded sound overlap with windows. Reading a piece faster
raises its pitch and its length stays. 40 to 80 ms suit drums, longer ones
suit tones [9]. Hold stops the read position, so a hit stays in the air. New
grains start exactly on the grid without a fade-in, otherwise the attack is lost.

### Filter tables

A frame is a curve of levels over frequency. The filter computes a minimum-phase
impulse response through the cepstrum [10], which puts the energy at the start:
no delay and no pre-ringing. A WAV file for the table holds single-cycle waves of
2048 samples, the levels of their harmonics are the curve. Harmonic 24 sits at the
cutoff.

### Compressor

The gain is computed in dB, with a soft knee, and smoothed there. Attack and release
then work alike at every level [11].

### Sidechain

`ctx.stems` holds all four stems as they came into the rack, so an effect can listen to one it does not
change. `sidechain` measures the drums in dB below their strong hits of the last seconds. So
`amount` is the reduction at a strong hit, for quiet and loud tracks alike. The reference moves slowly
towards louder hits, so that a single peak does not shift it. The release is a length in beats.

Live there is no lookahead, the first 3 ms of a hit overlap. `sidechain::bake` renders it into a whole
stem ahead of time and starts twice the attack time earlier.

### Envelope follower

`fx/follower.rs` turns the level of the music into a value from 0 to 1 and sets itself up:

- Level: mean square over 4 ms after a high-pass at 120 Hz, in dB.
- Attack and release come from the mean time between two onsets, as in [12], within
  3 to 15 ms and 25 to 350 ms.
- Range: a histogram of the level in steps of 1 dB, in which the weight of old values halves every 4 s.
  The 10th and 90th percentile are the learned range. Gaps, more than 36 dB below
  the loud parts, are not counted. Percentiles ignore single peaks, which a running minimum and maximum
  would follow for seconds.
- Output: a logistic curve with 0.1 and 0.9 at the two percentiles. It never reaches its ends, so
  nothing gets stuck there.
- The range is at least 3 dB wide, or a steady tone would become noise.

`rack::swing` adds the result to the knob's value on the 0 to 1 scale of the parameter. If the way would leave
the scale, all of it moves inwards.

A row of second-order all-pass filters is better for this than a long comb delay: a delay that
jumps with each hit bends the pitch.

### Sync to the beat

`ctx.beat` comes from the master grid. Do not use it as a phase directly:
it moves when a tempo or a grid changes. `BeatPhase` runs on evenly and is
pulled towards the beat.

## 4. Review of the old effects

| Effect | Problem | Now |
|--------|---------|-----|
| Delay | Changing the time clicked, 2 s at most, tempo was ignored | `echo` with gliding or fading times, in beats |
| Reverb | Freeverb: 8 combs per side, audible ringing, no pre-delay or low cut | `reverb`, `convolution` |
| Filter | Values changed in steps, jump at the middle | `filter` with smoothed values, two slopes, drive |
| Gain | Changes clicked | `utility` |
| All | Parameters as numbers from 0 to 1, found by index | Real units, found by name |

## 5. External effects

Builds with the features `clap-effects` and `pd-effects` can use `clap:<id>` and
`pd:<id>` as kinds of effects. `fx/external_adapter.rs` translates them. Known limits:

- All Pure Data patches share one instance of libpd. If several are open,
  their outputs are mixed together.
- Plugin windows are not connected to the editor. Parameters are set there or
  in the chain file.
- The default builds contain neither, so chains that use them do not play on the
  standalone player.

## 6. Sources

1. J. Dattorro, [Effect Design, Part 2](https://ccrma.stanford.edu/~dattorro/EffectDesignPart2.pdf). [Fractionally-addressed delay lines](https://arxiv.org/abs/cs/0005022)
2. J. O. Smith, [Phasing with 2nd-order allpass filters](https://ccrma.stanford.edu/~jos/pasp05/Phasing_2nd_Order_Allpass_Filters.html)
3. Kahles, Esqueda, Välimäki, [Oversampling for Nonlinear Waveshaping](https://acris.aalto.fi/ws/portalfiles/portal/34665796/ELEC_Kahles2019_Oversampling_JAES.pdf), JAES 2019
4. J. Chowdhury, [Antiderivative anti-aliasing](https://ccrma.stanford.edu/~jatin/Notebooks/adaa.html)
5. J. O. Smith, [FDN Reverberation](https://www.dsprelated.com/freebooks/pasp/FDN_Reverberation.html) and [Householder matrix](https://ccrma.stanford.edu/~jos/waveguide/Householder_Feedback_Matrix.html), [arXiv 2402.11216](https://arxiv.org/abs/2402.11216)
6. W. Gardner, Efficient Convolution without Input-Output Delay, JAES 1995. R. Avizienis, [real-time partitioned convolution](https://people.eecs.berkeley.edu/~krste/papers/rimas-ms.pdf)
7. Csound, [hilbert](https://csound.com/manual/opcodes/hilbert/)
8. S. Wardle, A Hilbert-Transformer Frequency Shifter for Audio, DAFx 1998
9. EPFL, [Granular synthesis](https://lcav.gitbook.io/dsp-labs/granular-synthesis/effect_description). Sound on Sound, [Granular Synthesis](https://www.soundonsound.com/techniques/granular-synthesis)
10. J. O. Smith, [Creating Minimum Phase Filters](https://ccrma.stanford.edu/~jos/filters/Creating_Minimum_Phase_Filters.html)
11. Giannoulis, Massberg, Reiss, Digital Dynamic Range Compressor Design, JAES 2012
12. D. Moffat, M. Sandler, [Adaptive ballistics control of dynamic range compression](https://djmoffat.github.io/files/19748.pdf). Giannoulis, Massberg, Reiss, Parameter Automation in a Dynamic Range Compressor, JAES 2013
