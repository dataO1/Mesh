#!/usr/bin/env bash
# Makes the .zip packages for Windows. Runs in the container:
#
#   packaging/container.sh windows packaging/build-windows.sh
#
# DEBUG_CONSOLE=1 in front makes programs that open a console with their log.
source /project/packaging/prepare-source.sh

TARGET=x86_64-pc-windows-gnu
CROSS=x86_64-w64-mingw32
export CC_x86_64_pc_windows_gnu=$CROSS-gcc CXX_x86_64_pc_windows_gnu=$CROSS-g++ AR_x86_64_pc_windows_gnu=$CROSS-ar
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$CROSS-gcc
# MinGW's own libraries become part of the programs
export RUSTFLAGS="-C link-args=-static-libgcc -C link-args=-static-libstdc++ -C link-args=-Wl,-Bstatic -C link-args=-lpthread -C link-args=-Wl,-Bdynamic"
# bindgen's Clang loses its own headers when it is told to compile for Windows
CLANG_INCLUDE=$(dirname "$(find /usr/lib/llvm-*/lib/clang -path '*/include/stdbool.h' | head -1)")
export BINDGEN_EXTRA_CLANG_ARGS="-I$CLANG_INCLUDE -D_GCC_MAX_ALIGN_T"
# Essentia and its libraries, compiled for Windows
export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH_x86_64_pc_windows_gnu=/opt/deps/lib/pkgconfig
# C++17 for essentia-sys. _BYTE_DEFINED: its std::byte clashes with "byte" in
# the Windows headers.
export CXXFLAGS_x86_64_pc_windows_gnu="-std=c++17 -I/opt/deps/include -D_USE_MATH_DEFINES -DTAGLIB_STATIC -DCHROMAPRINT_NODLL -D_BYTE_DEFINED"

CONSOLE=
[[ -n "${DEBUG_CONSOLE:-}" ]] && CONSOLE=console

# --no-default-features: without JACK, which only Linux has
echo "==> mesh-player"
cargo build --release --target $TARGET -p mesh-player --no-default-features --features "$CONSOLE"
echo "==> mesh-cue"
# load-dynamic: Microsoft's ONNX Runtime can't be linked with MinGW, so it is
# loaded when the program runs
cargo build --release --target $TARGET -p mesh-cue --no-default-features --features "load-dynamic,$CONSOLE"
echo "==> mesh-fx"
cargo build --release --target $TARGET -p mesh-core --bin mesh-fx --no-default-features

echo "==> Packages"
OUT=/dist/windows
rm -rf "$OUT"
mkdir -p "$OUT/mesh-player" "$OUT/mesh-cue"
cp "$CARGO_TARGET_DIR/$TARGET/release/mesh-player.exe" "$OUT/mesh-player/"
cp "$CARGO_TARGET_DIR/$TARGET/release/mesh-cue.exe" "$OUT/mesh-cue/"
cp "$CARGO_TARGET_DIR/$TARGET/release/mesh-fx.exe" "$OUT/mesh-cue/"
for dll in libstdc++-6.dll libgcc_s_seh-1.dll libwinpthread-1.dll; do
  cp "$($CROSS-gcc --print-file-name $dll)" "$OUT/mesh-player/"
  cp "$($CROSS-gcc --print-file-name $dll)" "$OUT/mesh-cue/"
done
cp "$(find /opt/deps -name essentia.dll | head -1)" /opt/onnxruntime/onnxruntime.dll "$OUT/mesh-cue/"
# The separation engine, checked for completeness when it was built
cp /opt/stems-cpp/*.dll /opt/stems-cpp/LICENSE-stems-cpp.txt "$OUT/mesh-cue/"
cd "$OUT"
zip -qr mesh-player_win.zip mesh-player
zip -qr mesh-cue_win.zip mesh-cue
ls -lh mesh-player mesh-cue ./*.zip
rm -r mesh-player mesh-cue
