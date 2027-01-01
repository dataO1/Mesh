//! Audio engine - Deck, Mixer, latency compensation
//!
//! This module contains the core audio engine components for the DJ player:
//! - [`Deck`]: Individual track player with stems and effect chains
//! - [`Mixer`]: Combines deck outputs with volume/filter controls
//! - [`LatencyCompensator`]: Per-stem latency compensation using delay lines
//! - [`AudioEngine`]: Main engine tying everything together
//!
//! # Multi-Threading Architecture
//!
//! The engine is designed for real-time audio processing with these patterns:
//!
//! ## 1. Pre-Allocation Strategy
//!
//! All buffers are pre-allocated at startup to [`MAX_BUFFER_SIZE`] (8192 samples),
//! eliminating allocations in the audio callback. This includes:
//! - Per-deck stem buffers (4 decks × 4 stems = 16 buffers)
//! - Latency compensation delay lines (16 ring buffers)
//! - Mixer channel buffers (4 channels)
//!
//! ## 2. Signal Flow
//!
//! ```text
//! Timeline (loops, slicer, linked stems) → time stretch (4 stems together)
//!   → mute/solo → effects → latency compensation → sum → mixer → master
//! ```
//! - Tracks are in memory, so each deck reads ahead by the stretcher's latency.
//!   [`Deck::position`] is what is heard ([`StretchHead`]).
//! - Jumps are prepared by a second head on a background thread
//!   ([`HeadFiller`]) and swapped in with a short crossfade ([`Playback`]).
//! - Effects come last, so knobs and mutes react at once, and echoes play out
//!   when a deck jumps, stops or is muted ([`FxChain`]).
//! - Decks and stems are spread over a few fixed threads ([`AudioPool`]).
//!
//! [`StretchHead`]: stretch_head::StretchHead
//! [`HeadFiller`]: head_filler::HeadFiller
//! [`Playback`]: playback::Playback
//! [`FxChain`]: fx_chain::FxChain
//! [`AudioPool`]: audio_pool::AudioPool
//!
//! ## 3. Lock-Free UI Reads
//!
//! [`DeckAtomics`] provides lock-free access to frequently-read state:
//! - Playhead position (for waveform display)
//! - Play/pause state (for UI indicators)
//! - Loop state (for loop markers)
//!
//! All atomics use `Ordering::Relaxed` since only visibility is required,
//! not synchronization with other memory operations.
//!
//! ## 4. Latency Compensation
//!
//! Different effect chains have different latencies. To keep stems phase-aligned:
//! ```text
//! Per-stem latency = effect_chain_latency
//! Compensation delay = max_latency - stem_latency
//! ```
//! The [`LatencyCompensator`] applies per-stem delays after parallel processing
//! but before summing, ensuring sample-accurate alignment.
//!
//! # Performance Characteristics
//!
//! | Metric | Value | Notes |
//! |--------|-------|-------|
//! | Audio buffer | 256 samples typical | ~5.8ms @ 44.1kHz |
//! | Lock hold time | <10µs | Microseconds only |
//! | Pre-allocated memory | ~1.5MB | Buffers for 4 decks |
//! | Max latency compensation | 4410 samples | 100ms @ 44.1kHz |

mod command;
mod audio_pool;
mod callback_report;
mod deck;
mod engine;

pub mod gc;
mod head_filler;
mod latency;
mod linked_stem;
mod master_clipper;
mod master_limiter;
mod channel_strip;
mod mixer;
mod playback;
pub mod scratch;
mod slicer;
mod stretch_head;
mod svf;
mod timeline;

pub use command::*;
pub use deck::*;
pub use engine::*;
pub use head_filler::{PlayStateChange, PlayStateReceiver};
pub use latency::*;
pub use linked_stem::*;
pub use master_clipper::*;
pub use master_limiter::*;
pub use channel_strip::ChannelStrip;
pub use mixer::*;
pub(crate) use mixer::GlobalFx;
pub use scratch::{InterpolationMethod, ScratchState};
pub use slicer::*;
