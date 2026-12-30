#!/usr/bin/env bash
# Builds mesh-cue's stem separation engine: stems.cpp (ggml) as a set of
# libraries that load each other at runtime. One build fits every computer:
# the program's own code picks the graphics card through Vulkan (AMD, NVIDIA,
# Intel) or, without one, the version for this processor.
#
#   packaging/stems-cpp/build.sh linux   <work folder> <output folder>
#   packaging/stems-cpp/build.sh windows <work folder> <output folder>
#
# "windows" cross-compiles with MinGW-w64 (posix threads). Needs git, cmake,
# ninja, a C++17 compiler, glslc, Vulkan headers and SPIRV-Headers. The last
# three can come from elsewhere:
#
#   GLSLC                 path of glslc
#   VULKAN_HEADERS        folder with include/vulkan/vulkan.h
#   SPIRV_HEADERS         folder with share/cmake/SPIRV-Headers
#
# The output is left alone if it was built from the same inputs.
set -euo pipefail

TARGET=$1 WORK=$2 OUT=$3
HERE=$(cd "$(dirname "$0")" && pwd)

# stems.cpp 0.1.10 (MIT). Keep in step with nix/packages/stems-cpp.nix.
REPO=https://github.com/betweentwomidnights/stems.cpp.git
COMMIT=ca26fa9f61be1a747d5534abb53c2f8344bde26c

STAMP=$(cat "$HERE/build.sh" "$HERE"/*.patch <(echo "$TARGET") | sha256sum | cut -d' ' -f1)
if [[ -f "$OUT/.built-from" && "$(cat "$OUT/.built-from")" == "$STAMP" ]]; then
  echo "    Separation engine already built (cached)"
  exit 0
fi

SRC="$WORK/src" BUILD="$WORK/build-$TARGET"
rm -rf "$SRC" "$BUILD" "$OUT"
mkdir -p "$SRC" "$BUILD" "$OUT"

echo "    Fetching stems.cpp ${COMMIT:0:7}..."
git -C "$SRC" init -q
git -C "$SRC" remote add origin "$REPO"
git -C "$SRC" fetch -q --depth 1 origin "$COMMIT"
git -C "$SRC" checkout -q FETCH_HEAD
git -C "$SRC" submodule update -q --init --depth 1
for patch in "$HERE"/*.patch; do
  git -C "$SRC" apply "$patch"
done

ARGS=(
  -G Ninja -DCMAKE_BUILD_TYPE=Release
  -DGGML_BACKEND_DL=ON -DGGML_CPU_ALL_VARIANTS=ON -DGGML_NATIVE=OFF
  # Faster matrix products on processors
  -DGGML_LLAMAFILE=ON
  # Only one part of the program calculates at a time, and OpenMP would be
  # one more library to ship
  -DGGML_OPENMP=OFF
  -DSTEMS_VULKAN=ON -DSTEMS_BUILD_TOOLS=OFF -DBUILD_TESTING=OFF
)
[[ -n "${GLSLC:-}" ]] && ARGS+=("-DVulkan_GLSLC_EXECUTABLE=$GLSLC")
[[ -n "${VULKAN_HEADERS:-}" ]] && ARGS+=("-DVulkan_INCLUDE_DIR=$VULKAN_HEADERS/include")
[[ -n "${SPIRV_HEADERS:-}" ]] && ARGS+=("-DSPIRV-Headers_DIR=$SPIRV_HEADERS/share/cmake/SPIRV-Headers")

case "$TARGET" in
  linux)
    # The parts find each other in their own folder
    ARGS+=(-DCMAKE_BUILD_WITH_INSTALL_RPATH=ON '-DCMAKE_INSTALL_RPATH=$ORIGIN')
    ;;
  windows)
    CROSS=x86_64-w64-mingw32
    # Windows has the Vulkan loader (vulkan-1.dll) from the graphics driver.
    # Linking needs only the names of the few functions that are called
    # directly. The engine asks the driver for all others.
    {
      echo "LIBRARY vulkan-1.dll"
      echo "EXPORTS"
      printf '%s\n' vkGetInstanceProcAddr vkGetDeviceProcAddr vkGetPhysicalDeviceFeatures2 vkCmdCopyBuffer
    } > "$WORK/vulkan-1.def"
    $CROSS-dlltool -d "$WORK/vulkan-1.def" -l "$WORK/libvulkan-1.a"
    cat > "$WORK/toolchain.cmake" << TOOLCHAIN
set(CMAKE_SYSTEM_NAME Windows)
set(CMAKE_SYSTEM_PROCESSOR AMD64)
set(CMAKE_C_COMPILER $CROSS-gcc-posix)
set(CMAKE_CXX_COMPILER $CROSS-g++-posix)
set(CMAKE_RC_COMPILER $CROSS-windres)
TOOLCHAIN
    # -muse-unaligned-vector-move: the stack is aligned to 16 bytes only on
    # Windows, but GCC stores AVX values there as if it were 32 or 64.
    # -static: no MinGW libraries next to the program, whose own copies are
    # for the other kind of threads. Their functions stay private to each part.
    FLAGS="-Wa,-muse-unaligned-vector-move"
    ARGS+=(
      "-DCMAKE_TOOLCHAIN_FILE=$WORK/toolchain.cmake"
      "-DCMAKE_C_FLAGS=$FLAGS" "-DCMAKE_CXX_FLAGS=$FLAGS -D_USE_MATH_DEFINES"
      "-DCMAKE_SHARED_LINKER_FLAGS=-static -Wl,--exclude-libs,ALL"
      "-DCMAKE_MODULE_LINKER_FLAGS=-static -Wl,--exclude-libs,ALL"
      "-DVulkan_LIBRARY=$WORK/libvulkan-1.a"
    )
    ;;
  *)
    echo "unknown target $TARGET" >&2
    exit 1
    ;;
esac

echo "    Configuring..."
cmake -S "$SRC" -B "$BUILD" "${ARGS[@]}" > "$WORK/configure-$TARGET.log" 2>&1 \
  || { tail -50 "$WORK/configure-$TARGET.log"; exit 1; }
echo "    Compiling (this takes a few minutes)..."
cmake --build "$BUILD" > "$WORK/build-$TARGET.log" 2>&1 \
  || { tail -50 "$WORK/build-$TARGET.log"; exit 1; }

# Copy the libraries under the names the parts look for
if [[ "$TARGET" == windows ]]; then
  cp "$BUILD"/bin/*.dll "$OUT/"
  mv "$OUT/libstems.dll" "$OUT/stems.dll"
  $CROSS-strip --strip-unneeded "$OUT"/*.dll
else
  for lib in "$BUILD"/bin/*.so "$BUILD"/bin/*.so.*; do
    # Of libname.so, .so.1 and .so.1.2.0, only the name other parts ask for
    name=$(basename "$lib")
    soname=$(objdump -p "$lib" 2>/dev/null | awk '$1 == "SONAME" { print $2 }')
    [[ -z "$soname" || "$soname" == "$name" ]] && cp -L "$lib" "$OUT/$name"
  done
  strip --strip-unneeded "$OUT"/*.so*
fi
{
  echo "mesh-cue's stem separation uses stems.cpp (https://github.com/betweentwomidnights/stems.cpp)"
  echo "and ggml (https://github.com/ggml-org/ggml)."
  echo
  echo "=== stems.cpp ==="
  cat "$SRC/LICENSE"
  echo
  echo "=== ggml ==="
  cat "$SRC/ggml/LICENSE"
} > "$OUT/LICENSE-stems-cpp.txt"

# Everything has to be there, a missing part would only show as a slow program
for part in stems stems-ggml stems-ggml-base stems-ggml-vulkan stems-ggml-cpu-x64 stems-ggml-cpu-haswell; do
  ls "$OUT"/*"$part".* > /dev/null || { echo "missing: $part" >&2; exit 1; }
done
echo "$STAMP" > "$OUT/.built-from"
ls -lh "$OUT"
