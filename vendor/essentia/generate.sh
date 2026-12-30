#!/usr/bin/env bash
# Writes `generated` for the installed version of Essentia. Run it in the
# development shell (nix develop), or in the image for Linux packages:
#
#   vendor/essentia/generate.sh
set -euo pipefail
cd "$(dirname "$0")/generator"
export USE_TENSORFLOW=0 CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/../../../target/essentia-generator}
rm -rf ../generated
cargo run -- ../generated
