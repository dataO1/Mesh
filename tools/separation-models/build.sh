#!/usr/bin/env bash
# Makes mesh-cue's stem separation models (*.gguf) from the ONNX files of
# earlier Mesh versions and checks them against the SHA-256 in the program.
#
#   tools/separation-models/build.sh <output folder>
#
# Needs python3 with numpy 2.6.0, onnx 1.24.0 and gguf 0.19.0. Other versions
# may write the same weights into a slightly different file.
set -euo pipefail

OUT=$1
HERE=$(cd "$(dirname "$0")" && pwd)
SOURCE="$HERE/../../crates/mesh-cue/src/separation"
RELEASE=https://github.com/dataO1/Mesh/releases/download/models
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$OUT"

fetch() {
  echo "Downloading $1"
  curl -fsSL --retry 5 --retry-all-errors -o "$WORK/$1" "$RELEASE/$1"
}

# The value of a field in a splitter's ModelFile
field() { sed -n "s/^ *$2: \(Some(\)\?\"\([^\"]*\)\".*/\2/p" "$SOURCE/$1.rs" | head -1; }

build() {
  local splitter=$1 script=$2 input=$3
  local name sum
  name=$(field "$splitter" name)
  sum=$(field "$splitter" sha256)
  python3 "$HERE/$script" "$WORK/$input" "$WORK/$name"
  echo "$sum  $WORK/$name" | sha256sum -c -
  mv "$WORK/$name" "$OUT/$name"
}

fetch htdemucs.onnx
fetch htdemucs.onnx.data
build htdemucs htdemucs_onnx_to_gguf.py htdemucs.onnx

fetch bs_roformer_sw_6stem_13s_fp16.onnx
build roformer roformer_onnx_to_gguf.py bs_roformer_sw_6stem_13s_fp16.onnx
