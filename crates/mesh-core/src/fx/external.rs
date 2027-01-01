//! Effects that are not part of Mesh: CLAP plugins (`clap:<id>`) and Pure
//! Data patches (`pd:<id>`). Both need a build with their feature.

use super::effects::{Effect, EffectKind};

/// Description of an external effect
pub fn kind(key: &str) -> Result<&'static EffectKind, String> {
    find(key)
}

/// Installed effects: key and name
pub fn installed() -> Vec<(String, String)> {
    all()
}

/// Load an external effect
pub fn create(key: &str) -> Result<Box<dyn Effect>, String> {
    load(key)
}

#[cfg(not(any(feature = "clap-effects", feature = "pd-effects")))]
fn find(key: &str) -> Result<&'static EffectKind, String> {
    Err(missing(key))
}

#[cfg(not(any(feature = "clap-effects", feature = "pd-effects")))]
fn load(key: &str) -> Result<Box<dyn Effect>, String> {
    Err(missing(key))
}

#[cfg(not(any(feature = "clap-effects", feature = "pd-effects")))]
fn all() -> Vec<(String, String)> {
    Vec::new()
}

#[allow(dead_code)]
fn missing(key: &str) -> String {
    let (name, feature) = if key.starts_with("pd:") { ("Pure Data patches", "pd-effects") } else { ("CLAP plugins", "clap-effects") };
    format!("`{key}`: this build cannot load {name} (build it with the feature `{feature}`)")
}

#[cfg(any(feature = "clap-effects", feature = "pd-effects"))]
pub use adapter::{all, find, load, scan};

#[cfg(any(feature = "clap-effects", feature = "pd-effects"))]
#[path = "external_adapter.rs"]
mod adapter;
