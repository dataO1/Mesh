# Effects

An FX knob in Mesh controls a **chain**: several effects that work together,
on all stems or only some, split into frequency bands or not. All effects are
native, run in time with the beat and add no latency.

- [Play](#play)
- [Build chains in mesh-cue](#build-chains-in-mesh-cue)
- [Chain files](#chain-files)
- [The `mesh-fx` tool, for agents and scripts](#the-mesh-fx-tool-for-agents-and-scripts)
- [List of effects](#list-of-effects)
- [CLAP plugins and Pure Data patches](#clap-plugins-and-pure-data-patches)

To write a new native effect, read the [FX Developer Guide](fx-plugin-dev-guide.md).

---

## Play

| Mode | Chains | Knobs |
|------|--------|-------|
| Global | Four, for everything you hear. They work after EQ, filter and fader, and on the cue bus too | One per chain |
| Per deck | One for each deck | One per deck |

Global is the default. Choose the mode and the chains before the set: in mesh-cue under **Effects >
Knobs and decks**, or in mesh-player under **Settings > Effects**.

**Neutral point.** A knob does nothing in its neutral position. *Middle* (default) is
for knobs that snap in the middle: the left and the right half do different
things. *Zero* is for other knobs: only the right half of a chain is used. Set it for
all knobs or for single ones in mesh-cue.

After a chain is loaded, its knob does nothing until it has passed neutral once.
So a knob that was left turned up never starts an effect by surprise.

**Beat length.** Each chain has a beat length from 1/32 to 16 beats, with
triplets (T) and dotted values (D). On the Kontrol F1, hold Shift and turn the encoder
to change it for the knob you moved last.

### Chains that come with Mesh

| Chain | Left | Right |
|-------|------|-------|
| Reverb Wash | Ping-pong echo | A hall that swallows the mix |
| Drum Suspend | Drum hits hang in the air and bend down | The same, bending up |
| Mid Band | The same, deeper | A wide bandpass without resonance that opens upwards with every hit. Bass and other above 120 Hz, the sub stays |
| Build Up | The tail of the track falls and everything gets dark | The tail of the track climbs in octaves and gets brighter. Neutral is the drop |

### On the USB stick

Each export copies the whole `fx` folder to the stick: chains, filter tables, impulse
responses, knob settings, mode and assignments. What you deleted in mesh-cue is deleted
on the stick too. A player without its own collection, like the Orange Pi, uses the chains of the first
stick that has some.

---

## Build chains in mesh-cue

Click **Effects** in the header. The chain plays on the loaded track while you work.

1. Choose a chain on the left, or **New**.
2. Choose the stems of a part. **+ Split** makes frequency bands, **+ Part** treats other
   stems differently.
3. Add effects with **+**. Each one shows what it does to the sound right now: its
   curve, echoes, grains or gain reduction. Click an effect to see the spectrum before
   (grey) and after it.
4. Choose what the dials set:
   - **effect values**: the sound in neutral and the start of both halves
   - **end of left half** / **end of right half**: turn a dial to where that half should
     take it. A ring around the dial shows the way, orange for left and blue for right.
   - **envelope follower**: turn a dial to where the loudest moments should take it, see
     below. Its ring is green.
5. Turn the big knob to hear it. The list next to it holds all values that the chosen half moves,
   with start, end, curve and the part of the way in which they move.
6. **Save**.

### Envelope follower

Lets the music move dials: the louder it is, the further they go. Each chain has one. What it
adds starts from wherever the knob has the value, and grows over the first third of the
knob's way.

It sets itself up. From the last seconds of the music it learns

- **threshold and range**: the levels between which the music moves. A quiet and a loud track
  both use almost the whole way. Peaks bend towards the end and do not stick to it.
- **attack and release**: short for fast hits, long for slow notes.

It also listens while the knob is at neutral, so it is ready when you turn it. The panel shows the last
5 seconds: on top the music (grey), its level (white line) and the learned range (green
band), below how far the dials are moved. Settings: the stems it hears, the frequencies
(above 120 Hz by default, so that a steady sub does not hide the hits) and the speed.

Times and choices cannot follow the music.

| Dial | |
|------|-|
| Drag up or down | Change, with Shift in fine steps |
| Double-click or right-click | Default value, or remove it from the half |
| Click on a time | Change between multiples of the chain's length (`1x`), beats (`1/4`) and milliseconds |
| Text field at the bottom | Type an exact value |

---

## Chain files

One YAML file per chain in `~/Music/mesh-collection/fx/chains/`. The editor and the
tool read and write the same files.

```yaml
name: Dark Dub
about: 'Right: echo and dirt on the synths. Left: they disappear.'
beats: 1/2D          # starting beat length
tails: ring          # ring: echoes play out at neutral, cut: they stop at once
parts:
- stems: [bass, other]     # vocals, drums, bass, other. Left out: all
  split: [150]             # Hz. One frequency makes two bands
  bands:
  - []                     # below 150 Hz: untouched
  - - use: echo            # above
      mix: 0
      mode: pingpong
      time: 1x             # follows the beat length of the chain
      feedback: 0.4
    - use: saturator
      id: dirt             # name for the knob. Left out: the kind of effect
      mix: 0
      drive: 12
  after:                   # after the bands are mixed again
  - use: filter
    mode: highpass
    cutoff: 20
knob:
  right:
  - set: echo.mix          # effect.parameter, or effect.mix for dry/wet
    to: 0.5                # value at the end of the knob
  - set: dirt.mix
    to: 1
    range: [0.5, 1]        # moves only in the second half of the way
  left:
  - set: filter.cutoff
    from: 20               # start. Left out: the value of the effect
    to: 2000
    curve: 0.3             # -1 acts early, 0 evenly, 1 late
```

The envelope follower has its own block, with the same kind of list as the knob:

```yaml
follower:
  stems: [bass]            # left out: all stems of the chain
  low_cut: 120             # Hz, hears only what is above, default 120
  high_cut: 20000          # and below this, default 20000
  speed: 1                 # 2 is twice as fast as learned, 0.25 to 4
  moves:
  - set: phaser.center
    to: 3000               # where the loudest moments take the value of the effect
```

- Without `split`, a part has `effects:` instead of `bands:`. With it, `effects:` work
  before the split.
- Values are in real units. What is left out has its default.
- Times: `1x` follows the chain, `1/8T` is a length in beats, `120ms` is fixed.
  A length of `1` is one beat, `1/4` a quarter of a beat.
- Choices like `mode` are fixed and cannot follow the knob.
- Limits: 32 effects per chain, 8 bands per part.

| Path in `fx/` | Content |
|------|---------|
| `chains/*.yaml` | Chains |
| `settings.yaml` | Mode, assignments, neutral points |
| `impulses/*.wav` | Impulse responses for `convolution`, up to 10 s |
| `tables/*.wav` | Wavetables for `filter_table`, 2048 samples per frame |

---

## The `mesh-fx` tool, for agents and scripts

`mesh-fx` comes with mesh-cue. In the repository, run it with
`cargo run --release -p mesh-core --no-default-features --bin mesh-fx --`.

```bash
mesh-fx list                     # all effects
mesh-fx list reverb              # parameters with range, default and meaning
mesh-fx list --json
mesh-fx check my-chain.yaml      # reads it, names the line of a mistake
mesh-fx render my-chain.yaml     # WAV files at several knob positions
mesh-fx analyse my-chain.yaml    # the same with measurements and spectrograms
```

Input is a built-in loop of drums, bass, chords and voice. Use `--in TRACK.flac --from 60
--bpm 174` for a track of the collection. All options: `mesh-fx --help`.

`analyse` writes:

| File | Shows |
|------|-------|
| `report.json` | Loudness, peak, brightness, width, mono compatibility, movement, hits per beat, level per band, CPU use: dry, at each position, and the change. For the envelope follower: learned range, attack, release, and how much of 0 to 1 it uses |
| `knob+1.png` ... | Spectrogram, dry on top and wet below, with lines on the beats |
| `sweep-*.png` | The knob on its way from neutral to each end |
| `release-*.png` | The knob at its end and back to neutral in the middle: what the tails do |
| `*.wav` | The audio of each picture |

The tool describes and does not judge. A way to work:

1. Write down what should be heard at neutral, halfway and at each end.
2. `list` the effects that could do it, write the chain, `check` it.
3. `analyse` it and compare the pictures and numbers with step 1. Is the sub where it
   should be? Does the loudness jump? Does the movement follow the beat?
4. Repeat on a real track.

---

## List of effects

Every effect also has `mix`. Parameters are listed with `mesh-fx list EFFECT`.

| Effect | Name | What it does |
|--------|------|--------------|
| `echo` | Echo | Delay in time with the beat |
| `reverb` | Reverb | Room, hall, plate and slap. `climb` sends the tail around again, moved by `pitch`: a riser |
| `convolution` | Convolution | Reverb from an impulse response |
| `grain` | Grain Shifter | Pitch in grains, suspends and freezes hits |
| `phaser` | Phaser | 1 to 48 moving notches. Mix 0.5 gives the deepest notches |
| `flanger` | Flanger / Chorus | Moving comb filter, or thickening with several voices |
| `barberpole` | Barber Pole | Endless rise or fall, frequency shifter |
| `tremolo` | Tremolo / Pan | Level or position moves with the beat |
| `filter` | Filter | Low-pass, high-pass, band-pass with adjustable width, notch |
| `filter_table` | Filter Table | Morphs through a table of filter curves |
| `eq` | EQ | Cuts, shelves and bells |
| `saturator` | Saturator | Harmonics and grit, with hardly any aliasing |
| `bitcrush` | Bitcrush | Old sampler, broken digital |
| `clipper` | Clipper | Cuts off peaks |
| `compressor` | Compressor | Evens out the level |
| `sidechain` | Sidechain | Level drops with the hits of another stem, the drums by default. Tunes itself to the track |
| `multiband` | Multiband Squeeze | Up and down compression in three bands (OTT style) |
| `transient` | Transient Shaper | More or less punch and tail |
| `utility` | Utility | Gain, width, pan |
| `riser` | Noise Riser | Filtered noise for build-ups |
| `shepard` | Shepard Tone | A tone that rises or falls forever |

---

## CLAP plugins and Pure Data patches

Normal builds contain neither. They need their own build:

```bash
cargo build --release -p mesh-cue -p mesh-player --features clap-effects,pd-effects
```

Plugins then appear at the end of the effect menu, as `clap:<id>` and `pd:<folder>` in chain
files. Chains that use them only play in such a build, so not on the standalone player. Their latency
is compensated. Plugin windows cannot be opened.

### Installing CLAP Plugins

#### Plugin Locations

Mesh scans the following directories for `.clap` plugin bundles at startup:

```
~/.clap/                      # User plugins (recommended)
/usr/lib/clap/                # System-wide plugins
/usr/local/lib/clap/          # Locally installed plugins
```

To install a CLAP plugin:

1. Download the `.clap` file from the plugin developer's site.
2. Place it in `~/.clap/` (create the directory if it does not exist).
3. Restart mesh. The plugin appears at the end of the effect menu.

#### Tested Plugins

The following CLAP plugins have been tested and work well with mesh:

- **LSP Plugins** -- Compressors, EQs, gates, reverbs, delays. Professional
  quality, open-source. Available from your distribution's package manager or
  [lsp-plug.in](https://lsp-plug.in/).
- **Dragonfly Reverb** -- Algorithmic room, hall, and plate reverbs.
- **Airwindows** -- Hundreds of boutique effects including saturation, tape
  emulation, and vintage EQ.
- **BYOD** -- Guitar amp simulation and distortion.
- **ChowTapeModel** -- Analog tape saturation.

#### Bundled Dependencies (Portable Setup)

On some systems (especially NixOS or other non-FHS distributions), CLAP plugins
may have missing shared library dependencies. You can bundle these dependencies
alongside the plugin for portability.

Mesh automatically adds a `lib/` subdirectory next to your `.clap` files to
`LD_LIBRARY_PATH` when loading plugins. To set this up:

1. Check for missing dependencies:
   ```bash
   ldd ~/.clap/my-plugin.clap | grep "not found"
   ```

2. Copy the missing libraries into a `lib/` folder alongside your plugins:
   ```
   ~/.clap/
   ├── my-plugin.clap
   └── lib/
       ├── libsndfile.so.1
       └── libcairo.so.2
   ```

3. Patch the RPATH so libraries can find each other:
   ```bash
   patchelf --set-rpath '$ORIGIN' ~/.clap/lib/*.so*
   patchelf --set-rpath '$ORIGIN/lib' ~/.clap/my-plugin.clap
   ```

#### CLAP Limitations

- **Plugin windows** are not shown. Set the parameters in the editor or the chain file.
- **Latency reporting**: Some plugins do not report correct latency at
  activation time. Mesh uses the latency the plugin reports when the chain is loaded.

---

### Creating Pure Data Effects

#### Directory Layout

PD effects live inside your mesh collection directory:

```
~/Music/mesh-collection/effects/pd/
├── my-effect/
│   ├── metadata.json        # Effect configuration (required)
│   └── my-effect.pd         # Pure Data patch (required, filename must match folder)
├── another-effect/
│   ├── metadata.json
│   └── another-effect.pd
├── externals/               # Shared PD external objects
│   ├── nn~.pd_linux
│   └── lib/
│       └── libtorch.so
└── models/                  # ML models for nn~ and similar externals
    └── rave-model.ts
```

Each effect gets its own folder. The `.pd` filename must match the folder name.

#### metadata.json Reference

Every PD effect requires a `metadata.json` file that tells mesh about the
effect's name, category, parameters, and requirements.

**Minimal example:**

```json
{
  "name": "My Filter",
  "category": "Filter",
  "latency_samples": 0
}
```

**Full example with all fields:**

```json
{
  "name": "Custom Resonant Filter",
  "category": "Filter",
  "author": "Your Name",
  "version": "1.0.0",
  "description": "A resonant lowpass filter with drive",
  "latency_samples": 0,
  "sample_rate": 48000,
  "requires_externals": [],
  "params": [
    {
      "name": "Cutoff",
      "default": 0.7,
      "min": 20.0,
      "max": 20000.0,
      "unit": "Hz"
    },
    {
      "name": "Resonance",
      "default": 0.3,
      "min": 0.0,
      "max": 1.0,
      "unit": ""
    },
    {
      "name": "Drive",
      "default": 0.0,
      "min": 0.0,
      "max": 10.0,
      "unit": "dB"
    }
  ]
}
```

**Field reference:**

| Field | Required | Description |
|-------|----------|-------------|
| `name` | Yes | Display name in the effect menu |
| `category` | Yes | Category for grouping (e.g., "Filter", "Delay", "Neural", "Utility") |
| `latency_samples` | Yes | Fixed latency in samples. Set to 0 if your effect has no lookahead. |
| `author` | No | Effect author |
| `version` | No | Version string |
| `description` | No | Short description of the effect |
| `sample_rate` | No | Sample rate the `latency_samples` value refers to. Defaults to 48000. Mesh scales the latency automatically if running at a different rate. |
| `requires_externals` | No | List of PD external objects the patch needs (e.g., `["nn~"]`). These must be present in `effects/pd/externals/`. |
| `params` | No | Up to 8 parameter definitions (see below) |

**Parameter fields:**

| Field | Required | Default | Description |
|-------|----------|---------|-------------|
| `name` | Yes | -- | Parameter display name |
| `default` | No | 0.5 | Default value, normalized 0.0 to 1.0 |
| `min` | No | -- | Minimum display value (for labeling only; PD receives the normalized 0--1 value) |
| `max` | No | -- | Maximum display value (for labeling only) |
| `unit` | No | -- | Unit label (e.g., "Hz", "ms", "%", "dB") |

**Important:** The `default` value must be between 0.0 and 1.0. The `min` and
`max` fields are for display purposes only -- PD always receives the normalized
value. Your patch is responsible for scaling the 0--1 range to the actual
parameter range.

#### Writing the PD Patch

Your PD patch receives stereo audio and parameter values through standard PD
mechanisms:

- **Audio input**: `[adc~ 1]` (left) and `[adc~ 2]` (right)
- **Audio output**: `[dac~ 1]` (left) and `[dac~ 2]` (right)
- **Parameters**: Received via `[r $0-param0]` through `[r $0-param7]`
  (normalized 0.0--1.0 values)
- **Bypass**: `[r $0-bypass]` sends 0 when the effect is active, allowing you to
  implement bypass gating

The `$0-` prefix ensures each effect instance is isolated (PD assigns a unique
number per patch instance).

**Getting started:** Copy the template from `examples/pd-effects/_template/` in
the mesh repository. It provides the complete I/O structure with audio routing,
parameter receivers, and bypass gating already wired up. You only need to fill
in the `[pd procesing]` subpatch with your DSP logic.

A working RAVE neural percussion example is also included at
`examples/pd-effects/rave-percussion/`.

#### PD Externals

If your patch uses external objects (anything not built into vanilla PD), place
them in the shared externals directory:

```
~/Music/mesh-collection/effects/pd/externals/
├── nn~.pd_linux         # The external object
└── lib/
    └── libtorch.so      # Runtime dependencies the external needs
```

List any required externals in your `metadata.json` under `requires_externals`.
Mesh checks for their presence before loading the effect and will report a clear
error if an external is missing.

#### RAVE Neural Effects

RAVE (Real-time Audio Variational autoEncoder) enables neural network audio
models to run as live effects. This allows for effects like timbre transfer,
neural percussion transformation, and generative audio processing -- all running
in real time on individual stems.

To use RAVE effects:

1. Build the nn~ PD external (if building mesh from source):
   ```bash
   nix run .#build-nn-tilde
   ```
   Place the resulting `nn~.pd_linux` in `effects/pd/externals/`.

2. Obtain a RAVE TorchScript model (`.ts` file) and place it in
   `effects/pd/models/`.

3. Create a PD patch that loads the model using `[nn~ model.ts]`.

See `examples/pd-effects/rave-percussion/` for a complete working example.

#### PD Limitations

- All patches share one instance of Pure Data. If several are open, their outputs are mixed together.
- Patches add 64 frames of latency, which Mesh compensates.
- PD effects add some CPU overhead compared to native built-in effects.
- RAVE neural models are CPU/GPU-intensive. They work well on desktop hardware
  but may struggle on embedded or low-power systems.
- Maximum of 8 parameters per effect.
