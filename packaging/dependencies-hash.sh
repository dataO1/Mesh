#!/usr/bin/env bash
# A checksum of the crates that Mesh uses, for the names of the build caches.
# Cargo.lock itself changes with every version of Mesh.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
{ grep -vxF "version = \"$VERSION\"" Cargo.lock; cat rust-toolchain.toml; } | sha256sum | cut -c1-16
