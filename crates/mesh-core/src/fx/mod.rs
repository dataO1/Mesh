//! Effects: one knob, one chain.
//!
//! * [`effects`] holds the native effects, [`param`] describes their values
//! * [`chain`] reads and writes chain files
//! * [`follower`] lets the level of the music move parameters
//! * [`rack`] runs chains on the audio thread, [`host`] swaps them
//! * [`library`] is the `fx` folder of a collection, [`loader`] builds racks
//!   in the background
//! * [`picture`] and [`live`] feed the editor, [`analyse`] the `mesh-fx` tool
//!
//! Parameters have real units (Hz, dB, beats). The audio thread never
//! allocates, locks or waits.

pub mod analyse;
pub mod assets;
pub mod chain;
pub mod control;
pub mod dsp;
pub mod effects;
pub mod external;
pub mod follower;
pub mod host;
pub mod library;
pub mod live;
pub mod loader;
pub mod param;
pub mod picture;
pub mod rack;
pub mod settings;
pub mod shift;
pub mod spectrum;

pub use chain::{Chain, EffectDef, FollowerDef, Mapping, Part, Problem, Source, StemName, Tails};
pub use control::{FxControl, KnobState};
pub use effects::{Ctx, EffectKind};
pub use host::{FxCommand, FxSystem, RackHost};
pub use library::Library;
pub use rack::{Clock, Edit, Rack, Slot};
pub use loader::{FxReady, FxResult, FxResults};
pub use param::show_beats;
pub use settings::{Mode, Neutral, Settings, KNOBS};
