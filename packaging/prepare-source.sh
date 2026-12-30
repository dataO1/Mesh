# Sourced by the scripts that run in the container: copies the source to where
# it can be written, and sets up Cargo. /build is kept between runs.
set -euo pipefail
export CARGO_HOME=/build/cargo CARGO_TARGET_DIR=/build/target CARGO_TERM_COLOR=${CARGO_TERM_COLOR:-auto}
# Without this, rustup would also want the developer's parts, like Clippy
export RUSTUP_TOOLCHAIN=$(sed -n 's/^channel = "\(.*\)"/\1/p' /project/rust-toolchain.toml)

rm -rf /build/src
mkdir -p /build/src "$CARGO_TARGET_DIR"
cd /project
find . -mindepth 1 -maxdepth 1 ! -name target ! -name dist ! -name .git ! -name .direnv -exec cp -a {} /build/src/ \;
cd /build/src
packaging/patched-crates.sh
