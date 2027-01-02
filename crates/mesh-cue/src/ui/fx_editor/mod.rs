//! Editor for effect chains: a chain is built, heard and seen here, and the
//! knobs of the player get their chains.

mod dial;
mod follower;
mod picture;
mod setup;
mod state;
mod view;

pub use state::{FxEditor, FxEditorMessage};
pub use view::view;
