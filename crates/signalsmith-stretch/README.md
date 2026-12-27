# signalsmith-stretch (vendored)

Copy of the [signalsmith-stretch](https://crates.io/crates/signalsmith-stretch) crate, version 0.1.3, with the C++ library it contains. Tests, tools and unused files are left out.

One addition: `Stretch::preset_default_split`, which turns on the library's `splitComputation`. It spreads the work evenly over the audio callbacks. The published crate does not expose it.
