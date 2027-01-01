#!/usr/bin/env bash
# Makes the .deb packages. Runs in the container:
#
#   packaging/container.sh linux packaging/build-linux.sh
#
# mesh-cue's package brings the libraries that are missing or too different in
# current systems, in /usr/lib/mesh: Essentia, FFmpeg 4, TagLib 2, ONNX Runtime
# and the separation engine.
source /project/packaging/prepare-source.sh

echo "==> mesh-player"
cargo build --release -p mesh-player

echo "==> mesh-cue"
# load-dynamic: ONNX Runtime is loaded when the program runs. The one that the
# ort crate would link needs a newer glibc.
cargo build --release -p mesh-cue --features load-dynamic

echo "==> mesh-fx"
cargo build --release -p mesh-core --bin mesh-fx

echo "==> Libraries"
RELEASE=$CARGO_TARGET_DIR/release
rm -rf "$RELEASE/bundled" "$RELEASE/stems-cpp" "$CARGO_TARGET_DIR/debian"
mkdir -p "$RELEASE/bundled"
for lib in libessentia.so libavcodec.so.58 libavformat.so.58 libavutil.so.56 libswresample.so.3 libtag.so.2; do
  cp -v "/opt/deps/lib/$lib" "$RELEASE/bundled/"
done
cp -v /opt/onnxruntime/libonnxruntime.so "$RELEASE/bundled/"
for file in "$RELEASE"/mesh-cue "$RELEASE"/mesh-player "$RELEASE"/bundled/*; do
  patchelf --set-rpath /usr/lib/mesh:/usr/lib/x86_64-linux-gnu:/usr/lib "$file"
done
# Its parts find each other in their own folder
cp -r /opt/stems-cpp "$RELEASE/stems-cpp"

echo "==> Packages"
cargo deb -p mesh-player --no-build --no-strip
cargo deb -p mesh-cue --no-build --no-strip

# A missing part would only show as a slow program or as an error on the
# user's computer
dpkg-deb -c "$CARGO_TARGET_DIR/debian/"mesh-cue_*.deb > /tmp/contents
for part in libessentia.so libstems.so libstems-ggml-vulkan.so libstems-ggml-cpu-haswell.so libonnxruntime.so; do
  grep -q "/usr/lib/mesh/$part" /tmp/contents || { echo "ERROR: $part is not in the package"; exit 1; }
done

rm -rf /dist/deb
mkdir -p /dist/deb
cp "$CARGO_TARGET_DIR"/debian/*.deb /dist/deb/
ls -lh /dist/deb
