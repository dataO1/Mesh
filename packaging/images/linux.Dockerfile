# Everything that the Linux packages need besides Mesh's own code: compilers,
# Rust, and the C and C++ libraries. Also runs mesh-cue's tests.
#
# Changes here make a new image. packaging/container.sh builds it, or downloads
# it if GitHub already has it.
#
# Ubuntu 22.04: programs built on it run on every system since glibc 2.35
# (Pop!_OS 22.04, Ubuntu 22.04, Debian 12, Linux Mint 21).

# The shader compiler and headers of the separation engine, the same as in
# flake.lock (Ubuntu's are too old): nixpkgs-pinned and nixpkgs
FROM docker.io/nixos/nix:2.32.4 AS shader-tools
RUN nix --extra-experimental-features 'nix-command flakes' build -o /glslc \
      'github:NixOS/nixpkgs/cad22e7d996aea55ecab064e84834289143e44a0#shaderc.bin' && \
    nix --extra-experimental-features 'nix-command flakes' build -o /headers \
      'github:NixOS/nixpkgs/0a961f2ba865a8881a7689536f72d7a37a9b0c9b#vulkan-headers' \
      'github:NixOS/nixpkgs/0a961f2ba865a8881a7689536f72d7a37a9b0c9b#spirv-headers' && \
    mkdir -p /out/nix/store /out/opt && \
    cp -a $(nix-store -qR /glslc* /headers /headers-1 | sort -u) /out/nix/store/ && \
    ln -s "$(readlink -f /glslc*)/bin/glslc" /out/opt/glslc && \
    ln -s "$(readlink -f /headers)" /out/opt/vulkan-headers && \
    ln -s "$(readlink -f /headers-1)" /out/opt/spirv-headers

FROM docker.io/library/ubuntu:22.04 AS base
ENV DEBIAN_FRONTEND=noninteractive
# CMake from its makers: libpd needs 3.25 or newer
RUN apt-get update -qq && \
    apt-get install -y -qq --no-install-recommends ca-certificates gpg wget && \
    wget -qO - https://apt.kitware.com/keys/kitware-archive-latest.asc | gpg --dearmor -o /usr/share/keyrings/kitware.gpg && \
    echo 'deb [signed-by=/usr/share/keyrings/kitware.gpg] https://apt.kitware.com/ubuntu/ jammy main' > /etc/apt/sources.list.d/kitware.list && \
    apt-get update -qq && \
    apt-get install -y -qq --no-install-recommends \
      build-essential cmake curl file git libclang-dev nasm ninja-build patchelf pkg-config python3 xz-utils yasm \
      libasound2-dev libchromaprint-dev libeigen3-dev libfftw3-dev libfontconfig1-dev \
      libjack-jackd2-dev libsamplerate0-dev libssl-dev libtag1-dev libudev-dev libvulkan-dev \
      libwayland-dev libx11-dev libx11-xcb-dev libxcb1-dev libxcursor-dev libxi-dev \
      libxkbcommon-dev libxrandr-dev libyaml-dev \
      mesa-vulkan-drivers && \
    rm -rf /var/lib/apt/lists/*
ENV PKG_CONFIG_PATH=/opt/deps/lib/pkgconfig \
    LD_LIBRARY_PATH=/opt/deps/lib \
    LIBRARY_PATH=/opt/deps/lib \
    CPLUS_INCLUDE_PATH=/opt/deps/include:/usr/include/eigen3

# FFmpeg 4: Essentia does not work with newer ones, which all systems have
FROM base AS ffmpeg
RUN curl -fsSL --retry 5 https://ffmpeg.org/releases/ffmpeg-4.4.4.tar.xz | tar xJ -C /tmp && \
    cd /tmp/ffmpeg-4.4.4 && \
    ./configure --prefix=/opt/deps --enable-shared --disable-static \
      --disable-programs --disable-doc --disable-avdevice --disable-postproc --disable-avfilter \
      --disable-network --disable-encoders --disable-muxers --disable-bsfs --disable-devices \
      --disable-filters --enable-small && \
    make -j"$(nproc)" && make install && rm -rf /tmp/ffmpeg-4.4.4

# TagLib 2: older systems have only 1.x
FROM base AS taglib
RUN git clone -q --depth 1 --branch v2.0.2 --recurse-submodules https://github.com/taglib/taglib.git /tmp/taglib && \
    cmake -S /tmp/taglib -B /tmp/taglib/build -G Ninja -DCMAKE_INSTALL_PREFIX=/opt/deps \
      -DBUILD_SHARED_LIBS=ON -DCMAKE_BUILD_TYPE=Release && \
    cmake --build /tmp/taglib/build && cmake --install /tmp/taglib/build && rm -rf /tmp/taglib

# Essentia, the same commit as in nix/common.nix. When it changes, run
# vendor/essentia/generate.sh.
FROM base AS essentia
COPY --from=ffmpeg /opt/deps /opt/deps
COPY --from=taglib /opt/deps /opt/deps
RUN mkdir /tmp/essentia && cd /tmp/essentia && git init -q && \
    git fetch -q --depth 1 https://github.com/MTG/essentia.git 17484ff0256169f14a959d62aa89a1463fead13f && \
    git checkout -q FETCH_HEAD && \
    python3 waf configure --prefix=/opt/deps --mode=release --fft=FFTW \
      --pkg-config-path=/opt/deps/lib/pkgconfig:/usr/lib/x86_64-linux-gnu/pkgconfig:/usr/share/pkgconfig && \
    python3 waf build -j"$(nproc)" && python3 waf install && \
    rm -rf /tmp/essentia

FROM base AS stems
COPY --from=shader-tools /out /
COPY packaging/stems-cpp /stems-cpp
RUN GLSLC=/opt/glslc VULKAN_HEADERS=/opt/vulkan-headers SPIRV_HEADERS=/opt/spirv-headers \
      /stems-cpp/build.sh linux /tmp/stems-cpp /opt/stems-cpp && rm -rf /tmp/stems-cpp

# ONNX Runtime for ML analysis, from Microsoft: it runs on older systems too
FROM base AS onnxruntime
RUN mkdir /opt/onnxruntime && \
    curl -fsSL --retry 5 https://github.com/microsoft/onnxruntime/releases/download/v1.32.0/onnxruntime-linux-x64-1.32.0.tgz | tar xz -C /tmp && \
    cp /tmp/onnxruntime-linux-x64-1.32.0/lib/libonnxruntime.so.1.32.0 /opt/onnxruntime/libonnxruntime.so

# Rust last: a new version then leaves everything above as it is
FROM base
LABEL org.opencontainers.image.title="Mesh build environment (Linux)" \
      org.opencontainers.image.description="Only for building Mesh, nothing to install. The programs are under Releases."
COPY --from=essentia /opt/deps /opt/deps
COPY --from=stems /opt/stems-cpp /opt/stems-cpp
COPY --from=onnxruntime /opt/onnxruntime /opt/onnxruntime
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo USE_TENSORFLOW=0 PATH=/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
COPY rust-toolchain.toml /tmp/rust-toolchain.toml
RUN version=$(sed -n 's/^channel = "\(.*\)"/\1/p' /tmp/rust-toolchain.toml) && \
    curl --proto '=https' -fsSL --retry 5 https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$version" && \
    cargo install --locked cargo-deb && rm -rf /opt/cargo/registry
