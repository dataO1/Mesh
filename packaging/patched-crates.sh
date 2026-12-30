#!/usr/bin/env bash
# Makes the changed crates that [patch.crates-io] in Cargo.toml points to,
# in the current folder
set -euo pipefail

fetch() {
  local name=$1 version=$2
  mkdir -p patches
  curl -sfL --retry 5 --retry-all-errors "https://static.crates.io/crates/$name/$name-$version.crate" | tar xz --no-same-owner -C patches
  rm -rf "patches/$name"
  mv "patches/$name-$version" "patches/$name"
}

# 32-bit floats, which Pure Data externals need
if [[ ! -d patches/libpd-sys ]]; then
  fetch libpd-sys 0.3.4
  sed -i 's/const PD_FLOATSIZE: &str = "64"/const PD_FLOATSIZE: \&str = "32"/' patches/libpd-sys/build.rs
fi
# c_char is i8 on x86 and u8 on ARM
if [[ ! -d patches/libpd-rs ]]; then
  fetch libpd-rs 0.2.0
  sed -i 's/\*const i8/\*const os::raw::c_char/g' patches/libpd-rs/src/functions/receive.rs
fi
