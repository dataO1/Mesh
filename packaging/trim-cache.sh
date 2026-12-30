#!/usr/bin/env bash
# Takes out of a build folder and a Cargo folder what the next run makes anew
# in any case, before GitHub stores them: there is room for only 10 GB.
#
#   packaging/trim-cache.sh <build folder> <Cargo folder>
set -euo pipefail
TARGET=$1 CARGO=$2
# Mesh's own code
find "$TARGET" -depth \( -name 'mesh[-_]*' -o -name 'libmesh_*' -o -name 'mesh-*.exe' \) -exec rm -rf {} +
rm -rf "$TARGET"/{debian,release/bundled,release/stems-cpp}
find "$TARGET" -type d \( -name incremental -o -name examples \) -prune -exec rm -rf {} +
# Unpacked copies of what is in registry/cache and git/db
rm -rf "$CARGO/registry/src" "$CARGO/git/checkouts"
du -sh "$TARGET" "$CARGO"
