# Smart Suggestions

## Overview

When toggled on in the collection browser, mesh looks at the tracks playing on
your decks and recommends what to play next. You choose what the suggestions
care about by assigning dimensions to three **suggestion slots**, and steer each
slot with a fader in the browser header or a mapped hardware control.

## Slots and Dimensions

Each slot is set to one of four options in **Settings > Suggestions > Slot 1 /
Slot 2 / Slot 3**:

| Dimension | Fader at 0.0 | Fader at 0.5 | Fader at 1.0 |
|---|---|---|---|
| **Key** | key falls | same key | key rises |
| **Energy** | calmer | same energy | harder |
| **Style** | most similar | somewhat different | most different |
| **Off** | slot unused | | |

Defaults: Slot 1 = Key, Slot 2 = Energy, Slot 3 = Off.

- Only dimensions assigned to a slot are scored. An unassigned dimension has no
  influence at all. "Energy at the middle" means *same energy*; "Energy not
  assigned" means *any energy*.
- A dimension can sit in one slot only. Choosing one that another slot already
  has swaps the two slots.
- A fader value belongs to the slot. If you change Slot 1 from Key to Energy,
  the fader position now means energy.
- An assigned slot without a mapped hardware control stays at the middle unless
  you move its slider in the browser header.
- Slots can be changed during a set. Saving the settings re-runs the query.

**Energy** is the stored intensity score of each track, ranked against the whole
library. **Style** is the audio similarity of two tracks (PCA embedding
distance), also ranked against the library.

Tempo is not scored or filtered. Mesh time-stretches, and mixing across genres
is intended.

## Browser Header

While suggestions are on, the header shows one small slider per assigned slot,
in slot order. Each slider follows its hardware control. The label shows the
dimension and the current position:

| Dimension | Below 0.35 | 0.35 to 0.65 | Above 0.65 |
|---|---|---|---|
| Key | KEY FALL | KEY HOLD | KEY RISE |
| Energy | NRG CALM | NRG HOLD | NRG HARD |
| Style | STYLE NEAR | STYLE MID | STYLE FAR |

Moving an assigned slot switches suggestions on. Queries run 300 ms after the
fader stops.

## Active Decks

A deck counts as active when it is playing with its channel volume above 0.

- A deck cued silently (volume 0) has not joined yet.
- A deck leaves when it is stopped or paused (after a 1 second debounce), when a
  different track is loaded, or when its volume has been 0 without a break for
  **16 bars** at the current global BPM (about 22 s at 174 BPM).
- If the volume comes back earlier, nothing changes. A short kill does not
  change the list.
- Muting stems does not count as silence.
- With no active deck, mesh shows opener suggestions: tracks with a long intro,
  matched to the Energy slot if Energy is assigned.

## Scoring

### Per dimension

- **Key** — Krumhansl or Camelot key-ring reward, steered by the Key slot (see
  [Key Compatibility Scoring](#key-compatibility-scoring)).
- **Energy** — a bell around a target intensity: the average of the active decks,
  moved up or down by the fader up to the **Transition Reach**.
- **Style** — a bell around a target distance from the active decks:
  `reach × (1 + bias)`, so 0 at the bottom (most similar), the reach in the
  middle and twice the reach at the top.

### Transition Reach

Shared by Energy and Style. It is the distance from the fader middle to either
end, in library rank:

| Setting | Reach |
|---|---|
| Tight | 10% of the library |
| Medium | 20% |
| Open | 30% |

### Several active decks

All active decks count at every fader position:

- **Key filter** — a candidate must be compatible with every active deck. If no
  track passes, mesh falls back to "compatible with at least one deck".
- **Key reward** — the average over all active decks. With two decks in Fm and
  Cm, Fm and Cm tracks rank above other compatible keys.
- **Energy** — the average intensity of the active decks.
- **Style** — the distance to the averaged embedding of all active decks.
- **Stem clash** — the worst clash over all active decks, separately for vocals
  and melodies.

### Combining dimensions

The rewards of the scored dimensions are combined with a weighted geometric
mean and a balance gate, so a track that is weak on one dimension cannot be
carried by the others. Unassigned dimensions are left out of the product, the
weights and the gate. With **Stem Complement** on, tracks whose vocals or
melodies clash with the active decks lose a little score.

### Variety

Each track gets a small fixed random offset (up to ±0.15) on top of its score.
Tracks with similar scores trade places, while a clearly better match still
beats a clearly worse one. The offset is redrawn only when the set of active
tracks changes. Moving a fader or changing settings never reshuffles the list,
and the same tracks on other decks keep the same order.

With all slots Off, the order comes from the key filter and the random offset
alone.

### Missing data

- Tracks without an embedding appear normally unless Style is assigned.
- Tracks without an intensity score count as average energy.
- Decks without a key are ignored for Key. If no active deck has a key, Key and
  the key filter are skipped.

## Key Filter

**Settings > Suggestions > Key Filter**:

- **Strict** — only compatible keys (same, adjacent, diagonal, mood shifts).
- **Relaxed** — also allows semitone and cross-key moves.
- **Off** — no harmonic filter.

The filter applies whether or not Key is assigned to a slot. Tracks from the
playlist you are browsing get a 50% more lenient filter.

## Key Compatibility Scoring

Two algorithms are available in **Settings > Suggestions > Key Matching**:

### Camelot Wheel

Classic DJ wheel with 12 positions and A (minor) / B (major) modes. Compatible
transitions are scored by distance on the wheel.

### Krumhansl Perceptual Model (default)

Based on Krumhansl–Kessler (1982) music psychology research. A 24×24 matrix of
perceptual key distances derived from listener probe-tone ratings. More nuanced
than Camelot for cross-mode transitions and subtle differences between
"adjacent" transitions.

With the Key slot in the middle, the same key scores highest. Moving it up aims
at energy-raising transitions (Strict: a whole-tone step up, Relaxed/Off: a
semitone up); moving it down aims at energy-cooling ones.

## Transition Types

| Transition | Direction | Description |
|---|---|---|
| SameKey | Neutral | Same key — safest possible |
| AdjacentUp | Raise | +1 on Camelot wheel — subtle energy lift |
| AdjacentDown | Cool | −1 on Camelot wheel — subtle energy drop |
| EnergyBoost | Raise | +2 on Camelot wheel — whole-tone lift |
| EnergyCool | Cool | −2 on Camelot wheel — whole-tone drop |
| MoodLift | Raise | Minor to major — emotional brightening |
| MoodDarken | Cool | Major to minor — emotional darkening |
| DiagonalUp | Raise | B(n) to A(n+1) — upward diagonal |
| DiagonalDown | Cool | A(n) to B(n−1) — downward diagonal |
| SemitoneUp | Raise | +1 semitone — dramatic energy raise |
| SemitoneDown | Cool | −1 semitone — dramatic energy drop |
| FarStep | Neutral | Large wheel distance, same mode |
| FarCross | Neutral | Large wheel distance, cross mode |
| Tritone | Cool | 6 semitones apart — maximum tension |

## Reason Tags

Each suggestion shows colored pills:

- **Key tag** (always first) — the transition type against the active deck it
  fits least, with an arrow for its direction (up = raises energy, down =
  cools, dash = neutral).
- **Similarity** — shown when Style is assigned. Green = very similar.
- **Energy** — green = more energy than the active decks, red = less.
- **Vocals / Lead** — with Stem Complement on: green = complementary, red =
  clashing.

A row with a green tint means you have played this track after one of the
active tracks before.

## MIDI and HID

Map a fader or knob to `global.suggestion_slot` with `slot: 0`, `1` or `2`. In
the MIDI learn wizard these are **Suggestion Slot 1 / 2 / 3** under Global
Controls. Old mappings using `deck.suggestion_energy` still work and drive Slot
1; mesh logs a warning asking you to remap them. See
[MIDI Controllers](midi-controllers.md).

## mesh-cue Graph View

The graph view has one slider and one on/off toggle per dimension (Key, Energy,
Style). Off means the dimension is not scored, like an unassigned slot. Defaults:
Key and Energy on, Style off, all sliders in the middle. The graph view shows
plain scores without the random offset, so with the same dimensions, values and
settings it scores a track the same as mesh-player.

## Known Limitations

- Style needs PCA embeddings. Tracks imported before embeddings existed need a
  re-analysis in mesh-cue.
- Energy needs stored intensity scores. Tracks without one count as average.
- Very small collections (under 50 tracks) may not produce diverse suggestions.
