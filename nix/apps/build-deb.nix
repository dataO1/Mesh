# Container-based portable .deb packaging
# Uses Ubuntu 22.04 for glibc 2.35 compatibility (Pop!_OS 22.04, Ubuntu 22.04+)
#
# Usage:
#   nix run .#build-deb
#
# Output: dist/deb/mesh-player_*.deb, mesh-cue_*.deb
#
# Prerequisites:
#   - Podman or Docker installed and running
#   - NixOS: virtualisation.podman.enable = true (or docker)
#
# Why container? Nix uses a newer glibc than most distros. Building in Ubuntu 22.04
# ensures the binaries work on Pop!_OS 22.04, Ubuntu 22.04, Debian 12, etc.
#
# ═══════════════════════════════════════════════════════════════════════════════
# ARCHITECTURE OVERVIEW
# ═══════════════════════════════════════════════════════════════════════════════
#
# This builds portable .deb packages that work on older distros by:
#   1. Building in Ubuntu 22.04 container (glibc 2.35)
#   2. Bundling libraries not available in older distros:
#      - libessentia.so (not packaged in any distro)
#      - FFmpeg 4.x libs (distros have FFmpeg 6.x, ABI incompatible)
#      - libtag.so.2 (TagLib 2.x, older distros have 1.x)
#   3. Setting rpath to /usr/lib/mesh/ for bundled libs
#
# Graphics cards:
#   - One mesh-cue package for every computer. Its stem separation engine
#     (packaging/stems-cpp/build.sh) uses the graphics card through Vulkan
#     (AMD, NVIDIA, Intel) and the processor if there is none
#
# ═══════════════════════════════════════════════════════════════════════════════
{ pkgs }:

pkgs.writeShellApplication {
  name = "build-deb";
  runtimeInputs = with pkgs; [ podman coreutils ];
  # SC2016: Variables inside single-quoted heredoc are expanded by the container's shell
  excludeShellChecks = [ "SC2016" ];
  text = ''
    set -euo pipefail

    # Auto-detect container runtime: prefer docker (works in CI without user namespaces),
    # fall back to podman (NixOS local dev). Check /usr/bin first to find system docker
    # before nix-provided podman on PATH.
    if command -v docker &>/dev/null; then
      CTR=docker
    elif command -v podman &>/dev/null; then
      CTR=podman
    else
      echo "ERROR: Neither docker nor podman found in PATH"
      echo "On NixOS, enable: virtualisation.podman.enable = true"
      exit 1
    fi

    echo "╔═══════════════════════════════════════════════════════════════════════╗"
    echo "║           Portable .deb Build (Ubuntu 22.04 Container)                ║"
    echo "╚═══════════════════════════════════════════════════════════════════════╝"
    echo ""

    # Determine project root (where Cargo.toml is)
    PROJECT_ROOT="$(pwd)"
    if [[ ! -f "$PROJECT_ROOT/Cargo.toml" ]]; then
      echo "ERROR: Must be run from project root (where Cargo.toml is)"
      exit 1
    fi

    OUTPUT_DIR="$PROJECT_ROOT/dist/deb"
    TARGET_DIR="$PROJECT_ROOT/target/deb-build"
    # Ubuntu 22.04 = glibc 2.35 (compatible with Pop!_OS 22.04+)
    IMAGE="docker.io/library/ubuntu:22.04"

    echo "Project root:    $PROJECT_ROOT"
    echo "Output dir:      $OUTPUT_DIR"
    echo "Container:       $IMAGE"
    echo ""

    # Create output directory
    mkdir -p "$OUTPUT_DIR"
    mkdir -p "$TARGET_DIR"

    echo "==> Pulling Ubuntu 22.04 image (if needed)... [$CTR]"
    $CTR pull "$IMAGE" || {
      echo "Failed to pull image. Is $CTR running?"
      echo "On NixOS, enable: virtualisation.podman.enable = true"
      exit 1
    }

    echo ""
    echo "==> Building .deb packages in Ubuntu 22.04 container..."
    echo "    (First run installs build deps, subsequent builds are faster)"
    echo ""

    # Run the build in the container. Ubuntu 22.04 has no shader compiler
    # (glslc) and too old Vulkan headers, so these come from Nix. They are only
    # used during the build.
    $CTR run --rm -i \
      -v "$PROJECT_ROOT:/project:ro" \
      -v "$TARGET_DIR:/build:rw" \
      -v "$OUTPUT_DIR:/output:rw" \
      -v /nix/store:/nix/store:ro \
      -e "GLSLC=${pkgs.lib.getBin pkgs.shaderc-pinned}/bin/glslc" \
      -e "VULKAN_HEADERS=${pkgs.vulkan-headers}" \
      -e "SPIRV_HEADERS=${pkgs.spirv-headers}" \
      -w /project \
      "$IMAGE" \
      bash << 'CONTAINER_SCRIPT'
        set -e

        # =====================================================================
        # Phase 1: Install build tools and dependencies
        # =====================================================================
        echo "==> [1/9] Installing build dependencies..."
        echo "    Updating apt cache..."
        export DEBIAN_FRONTEND=noninteractive
        apt-get update -qq

        # Install CMake 3.25+ from Kitware APT repo (Ubuntu 22.04 ships 3.22, libpd needs 3.25)
        echo "    Adding Kitware APT repository for CMake 3.25+..."
        apt-get install -y ca-certificates gpg wget 2>&1 | grep -E "^(Setting up|Processing)" || true
        wget -qO - https://apt.kitware.com/keys/kitware-archive-latest.asc | gpg --dearmor -o /usr/share/keyrings/kitware-archive-keyring.gpg
        echo 'deb [signed-by=/usr/share/keyrings/kitware-archive-keyring.gpg] https://apt.kitware.com/ubuntu/ jammy main' > /etc/apt/sources.list.d/kitware.list
        apt-get update -qq

        echo "    Installing packages (this takes 1-2 minutes on first run)..."
        apt-get install -y \
          curl \
          build-essential \
          pkg-config \
          cmake \
          ninja-build \
          git \
          python3 \
          patchelf \
          libclang-dev \
          libasound2-dev \
          libvulkan-dev \
          libxkbcommon-dev \
          libwayland-dev \
          libfontconfig1-dev \
          libx11-dev \
          libx11-xcb-dev \
          libxcb1-dev \
          libxcursor-dev \
          libxrandr-dev \
          libxi-dev \
          libssl-dev \
          libudev-dev \
          libjack-jackd2-dev \
          libfftw3-dev \
          libtag1-dev \
          libchromaprint-dev \
          libsamplerate0-dev \
          libyaml-dev \
          libeigen3-dev \
          yasm \
          nasm \
          2>&1 | grep -E "^(Get:|Hit:|Fetched|Setting up|Processing)" || true

        echo "    Build dependencies installed."

        # Use cached Rust installation in build volume
        export RUSTUP_HOME=/build/rustup
        export CARGO_HOME=/build/cargo

        echo ""
        echo "==> [2/9] Setting up Rust toolchain..."
        echo "    Cache contents: $(ls /build 2>/dev/null | tr '\n' ' ' || echo '(empty)')"

        if [[ -f "$CARGO_HOME/bin/cargo" ]]; then
          echo "    Rust already installed (cached)"
        else
          echo "    Installing Rust (will be cached for future builds)..."
          curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --default-toolchain none
        fi
        export PATH="$CARGO_HOME/bin:$PATH"
        # The Rust version that every build uses
        export RUSTUP_TOOLCHAIN=$(sed -n "s/^channel = \"\(.*\)\"/\1/p" /project/rust-toolchain.toml)
        rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal

        if [[ -f "$CARGO_HOME/bin/cargo-deb" ]]; then
          echo "    cargo-deb already installed (cached)"
        else
          echo "    Installing cargo-deb..."
          cargo install cargo-deb
        fi
        echo "    Rust toolchain ready."

        # =====================================================================
        # Phase 3: Build FFmpeg 4.x (distros have 6.x which is ABI-incompatible)
        # =====================================================================
        echo ""
        echo "==> [3/9] Building FFmpeg 4.x (required by Essentia)..."
        DEPS_PREFIX=/build/deps
        mkdir -p "$DEPS_PREFIX"/{lib,include,lib/pkgconfig}

        if [[ -f "$DEPS_PREFIX/lib/libavcodec.so.58" ]]; then
          echo "    Already built (cached)"
        else
          echo "    Downloading FFmpeg 4.4.4..."
          cd /tmp
          curl -L https://ffmpeg.org/releases/ffmpeg-4.4.4.tar.xz | tar xJ
          cd ffmpeg-4.4.4
          echo "    Configuring..."
          ./configure --prefix="$DEPS_PREFIX" \
            --enable-shared --disable-static \
            --disable-programs --disable-doc \
            --disable-avdevice --disable-postproc --disable-avfilter \
            --disable-network --disable-encoders --disable-muxers \
            --disable-bsfs --disable-devices --disable-filters \
            --enable-small
          echo "    Compiling (this takes a few minutes)..."
          make -j$(nproc)
          echo "    Installing..."
          make install
          cd /project
          rm -rf /tmp/ffmpeg-4.4.4
          echo "    FFmpeg 4.4.4 build complete!"
        fi

        # =====================================================================
        # Phase 4: Build TagLib 2.x (older distros only have 1.x)
        # =====================================================================
        echo ""
        echo "==> [4/9] Building TagLib 2.x (audio metadata library)..."
        if [[ -f "$DEPS_PREFIX/lib/libtag.so.2" ]]; then
          echo "    Already built (cached)"
        else
          cd /tmp
          echo "    Cloning TagLib 2.0.2 with submodules..."
          git clone --depth 1 --branch v2.0.2 --recurse-submodules https://github.com/taglib/taglib.git taglib-2.0.2
          cd taglib-2.0.2
          mkdir build && cd build
          echo "    Configuring..."
          if ! cmake .. -DCMAKE_INSTALL_PREFIX="$DEPS_PREFIX" \
            -DBUILD_SHARED_LIBS=ON \
            -DCMAKE_BUILD_TYPE=Release; then
            echo "ERROR: TagLib cmake failed"
            exit 1
          fi
          echo "    Compiling..."
          if ! make -j$(nproc); then
            echo "ERROR: TagLib make failed"
            exit 1
          fi
          echo "    Installing..."
          make install
          cd /project
          rm -rf /tmp/taglib-2.0.2
          echo "    TagLib 2.0.2 build complete!"
        fi

        # =====================================================================
        # Phase 5: Build Essentia (not packaged in any distro)
        # =====================================================================
        echo ""
        echo "==> [5/9] Building Essentia (audio analysis library)..."
        if [[ -f "$DEPS_PREFIX/lib/libessentia.so" ]]; then
          echo "    Already built (cached)"
        else
          cd /tmp

          # Set environment to find our FFmpeg and TagLib
          export PKG_CONFIG_PATH="$DEPS_PREFIX/lib/pkgconfig:$PKG_CONFIG_PATH"
          export LD_LIBRARY_PATH="$DEPS_PREFIX/lib:$LD_LIBRARY_PATH"
          export LIBRARY_PATH="$DEPS_PREFIX/lib:$LIBRARY_PATH"
          export CPLUS_INCLUDE_PATH="$DEPS_PREFIX/include:$CPLUS_INCLUDE_PATH"

          echo "    Cloning Essentia repository..."
          # Pin to same commit as nix/common.nix — Essentia master now requires
          # FFmpeg 5.1+ (ch_layout API) but we build against FFmpeg 4.4.x
          ESSENTIA_REV="17484ff0256169f14a959d62aa89a1463fead13f"
          mkdir essentia && cd essentia
          git init -q
          git remote add origin https://github.com/MTG/essentia.git
          git fetch --depth 1 origin "$ESSENTIA_REV"
          git checkout -q FETCH_HEAD

          echo "    Configuring..."
          # Include both our custom deps AND system paths for eigen3, fftw3, etc.
          FULL_PKG_PATH="$DEPS_PREFIX/lib/pkgconfig:/usr/lib/x86_64-linux-gnu/pkgconfig:/usr/lib/pkgconfig:/usr/share/pkgconfig"
          python3 waf configure \
            --prefix="$DEPS_PREFIX" \
            --pkg-config-path="$FULL_PKG_PATH" \
            --mode=release \
            --fft=FFTW

          echo "    Compiling (this takes 3-5 minutes)..."
          python3 waf build -j$(nproc)

          echo "    Installing..."
          python3 waf install

          cd /project
          rm -rf /tmp/essentia
          echo "    Essentia build complete!"
        fi

        # =====================================================================
        # Phase 6: Build the stem separation engine (stems.cpp)
        # =====================================================================
        echo ""
        echo "==> [6/9] Building the stem separation engine..."
        STEMS_DIR=/build/stems-cpp
        /project/packaging/stems-cpp/build.sh linux /tmp/stems-cpp "$STEMS_DIR"
        rm -rf /tmp/stems-cpp

        # Update library search paths
        export PKG_CONFIG_PATH="$DEPS_PREFIX/lib/pkgconfig:$PKG_CONFIG_PATH"
        export LD_LIBRARY_PATH="$DEPS_PREFIX/lib:$LD_LIBRARY_PATH"
        export LIBRARY_PATH="$DEPS_PREFIX/lib:$LIBRARY_PATH"
        export CPLUS_INCLUDE_PATH="$DEPS_PREFIX/include:/usr/include/eigen3:$CPLUS_INCLUDE_PATH"

        # =====================================================================
        # Phase 7: Build Rust applications
        # =====================================================================
        echo ""
        echo "==> [7/9] Building Rust applications..."

        # Copy source to writable location (container mounts /project as read-only)
        # Exclude 'target' dir to avoid circular copy (target/deb-build is mounted as /build)
        echo "    Syncing source to build directory..."
        rm -rf /build/src
        mkdir -p /build/src
        cd /project
        find . -maxdepth 1 ! -name target ! -name . -exec cp -r {} /build/src/ \;
        cd /build/src

        # Create patched crates (patches/ is in .gitignore, not in git checkout)
        # [patch.crates-io] in Cargo.toml points to patches/libpd-sys and patches/libpd-rs
        if [ ! -d "patches/libpd-sys" ]; then
          echo "    Creating patched libpd-sys (32-bit floats)..."
          mkdir -p patches
          cd /tmp
          curl -sfL --retry 5 --retry-all-errors https://static.crates.io/crates/libpd-sys/libpd-sys-0.3.4.crate -o libpd-sys.tar.gz
          tar xzf libpd-sys.tar.gz -C /build/src/patches
          mv /build/src/patches/libpd-sys-* /build/src/patches/libpd-sys
          sed -i 's/const PD_FLOATSIZE: &str = "64"/const PD_FLOATSIZE: \&str = "32"/' /build/src/patches/libpd-sys/build.rs
          cd /build/src
        fi
        if [ ! -d "patches/libpd-rs" ]; then
          echo "    Creating patched libpd-rs (c_char portability)..."
          cd /tmp
          curl -sfL --retry 5 --retry-all-errors https://static.crates.io/crates/libpd-rs/libpd-rs-0.2.0.crate -o libpd-rs.tar.gz
          tar xzf libpd-rs.tar.gz -C /build/src/patches
          mv /build/src/patches/libpd-rs-* /build/src/patches/libpd-rs
          sed -i 's/\*const i8/\*const os::raw::c_char/g' /build/src/patches/libpd-rs/src/functions/receive.rs
          cd /build/src
        fi

        # Use cached target directory (persists compiled dependencies between runs)
        export CARGO_TARGET_DIR=/build/target

        # Environment for essentia-sys
        export USE_TENSORFLOW=0

        echo "    Building mesh-player..."
        echo "    (First build compiles all dependencies, subsequent builds are incremental)"
        cargo build --release -p mesh-player

        echo ""
        echo "    Building mesh-cue..."
        # Always use load-dynamic to avoid glibc version mismatch with ort's pre-built binaries
        # (pyke.io binaries are built against glibc 2.38+, Ubuntu 22.04 has 2.35)
        #
        # WORKAROUND: Build essentia first without load-dynamic feature
        # load-dynamic causes essentia-codegen to fail (cargo feature/build order issue)
        echo "    Building essentia first (without load-dynamic)..."
        cargo build --release -p essentia -p essentia-sys 2>/dev/null || true

        cargo build --release -p mesh-cue --features load-dynamic
        echo "    Rust builds complete!"

        # =====================================================================
        # Phase 8: Prepare bundled libraries
        # =====================================================================
        echo ""
        echo "==> [8/9] Bundling libraries for portability..."
        mkdir -p "$CARGO_TARGET_DIR/release/bundled"

        # ONNX Runtime for ML analysis, from Microsoft (compatible with older glibc)
        ORT_VERSION="1.32.0"
        ORT_CACHE="/build/onnxruntime-cpu-$ORT_VERSION"
        ORT_TARBALL="onnxruntime-linux-x64-$ORT_VERSION"

        if [[ -f "$ORT_CACHE/libonnxruntime.so" ]]; then
          echo "    ONNX Runtime already downloaded (cached)"
        else
          echo "    Downloading ONNX Runtime $ORT_VERSION from Microsoft..."
          mkdir -p "$ORT_CACHE"
          cd /tmp
          curl -sL "https://github.com/microsoft/onnxruntime/releases/download/v$ORT_VERSION/$ORT_TARBALL.tgz" | tar xz
          cp "$ORT_TARBALL/lib/libonnxruntime.so.$ORT_VERSION" "$ORT_CACHE/libonnxruntime.so"
          rm -rf "$ORT_TARBALL"
          cd /build/src
          echo "    Downloaded ONNX Runtime $ORT_VERSION"
        fi

        echo "    Copying libraries to bundle..."
        cp -v "$DEPS_PREFIX/lib/libessentia.so" "$CARGO_TARGET_DIR/release/bundled/"
        cp -v "$DEPS_PREFIX/lib/libavcodec.so.58" "$CARGO_TARGET_DIR/release/bundled/"
        cp -v "$DEPS_PREFIX/lib/libavformat.so.58" "$CARGO_TARGET_DIR/release/bundled/"
        cp -v "$DEPS_PREFIX/lib/libavutil.so.56" "$CARGO_TARGET_DIR/release/bundled/"
        cp -v "$DEPS_PREFIX/lib/libswresample.so.3" "$CARGO_TARGET_DIR/release/bundled/"
        cp -v "$DEPS_PREFIX/lib/libtag.so.2" "$CARGO_TARGET_DIR/release/bundled/"
        cp -v "$ORT_CACHE/libonnxruntime.so" "$CARGO_TARGET_DIR/release/bundled/"
        # The separation engine's parts find each other in their own folder, so
        # they are packaged as they are (not patched below)
        rm -rf "$CARGO_TARGET_DIR/release/stems-cpp"
        cp -r "$STEMS_DIR" "$CARGO_TARGET_DIR/release/stems-cpp"

        echo ""
        echo "    Patching rpath for portability..."
        patchelf --set-rpath "/usr/lib/mesh:/usr/lib/x86_64-linux-gnu:/usr/lib" "$CARGO_TARGET_DIR/release/mesh-cue"
        patchelf --set-rpath "/usr/lib/mesh:/usr/lib/x86_64-linux-gnu:/usr/lib" "$CARGO_TARGET_DIR/release/mesh-player"

        for lib in "$CARGO_TARGET_DIR"/release/bundled/*.so*; do
          echo "    Patching: $(basename $lib)"
          patchelf --set-rpath "/usr/lib/mesh:/usr/lib/x86_64-linux-gnu:/usr/lib" "$lib" 2>/dev/null || true
        done

        echo ""
        echo "    Bundled libraries:"
        ls -lh "$CARGO_TARGET_DIR/release/bundled/"

        # =====================================================================
        # Phase 9: Create .deb packages
        # =====================================================================
        echo ""
        echo "==> [9/9] Creating .deb packages..."
        echo "    Building mesh-player.deb..."
        cargo deb -p mesh-player --no-build --no-strip

        echo "    Building mesh-cue.deb..."
        cargo deb -p mesh-cue --no-build --no-strip

        # The package must hold the whole engine: a missing part would only
        # show as a slow program or as an error on the user's computer
        dpkg-deb -c "$CARGO_TARGET_DIR/debian/"mesh-cue_*.deb > /tmp/contents
        for part in libstems.so libstems-ggml-vulkan.so libstems-ggml-cpu-haswell.so libonnxruntime.so; do
          grep -q "/usr/lib/mesh/$part" /tmp/contents || { echo "ERROR: $part is not in the package"; exit 1; }
        done

        # Copy to output
        cp "$CARGO_TARGET_DIR/debian/"*.deb /output/

        echo ""
        echo "=========================================="
        echo "Packages created successfully:"
        ls -lh /output/*.deb
        echo "=========================================="
CONTAINER_SCRIPT

    echo ""
    echo "╔═══════════════════════════════════════════════════════════════════════╗"
    echo "║                        Build Complete!                                ║"
    echo "╠═══════════════════════════════════════════════════════════════════════╣"
    echo "║  Portable .deb packages ready in dist/deb/                            ║"
    echo "║                                                                       ║"
    echo "║  Compatible with:                                                     ║"
    echo "║    - Pop!_OS 22.04+                                                   ║"
    echo "║    - Ubuntu 22.04+                                                    ║"
    echo "║    - Debian 12+                                                       ║"
    echo "║    - Linux Mint 21+                                                   ║"
    echo "║                                                                       ║"
    echo "║  Install with: sudo dpkg -i mesh-*.deb                                ║"
    echo "║                sudo apt-get install -f  # fix dependencies            ║"
    echo "╚═══════════════════════════════════════════════════════════════════════╝"
    echo ""
    echo "Distribution packages:"
    ls -lh "$OUTPUT_DIR/"*.deb 2>/dev/null || echo "  (no packages created)"
  '';
}
