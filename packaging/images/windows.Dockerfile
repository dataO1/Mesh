# Everything that the Windows packages need besides Mesh's own code: MinGW-w64,
# Rust, and the C and C++ libraries, compiled for Windows.
#
# Changes here make a new image. packaging/container.sh builds it, or downloads
# it if GitHub already has it.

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

FROM docker.io/library/debian:bookworm AS base
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update -qq && \
    apt-get install -y -qq --no-install-recommends \
      build-essential ca-certificates cmake curl file g++-mingw-w64-x86-64 gcc-mingw-w64-x86-64 git \
      libclang-dev nasm ninja-build perl pkg-config python3 unzip xz-utils yasm zip && \
    rm -rf /var/lib/apt/lists/*
COPY packaging/images/windows/toolchain.cmake /opt/toolchain.cmake

FROM base AS fftw
RUN curl -fsSL --retry 5 http://www.fftw.org/fftw-3.3.10.tar.gz | tar xz --no-same-owner -C /tmp && \
    cd /tmp/fftw-3.3.10 && \
    ./configure --host=x86_64-w64-mingw32 --prefix=/opt/deps --enable-float --enable-static --disable-shared \
      --with-our-malloc16 --disable-fortran && \
    make -j"$(nproc)" && make install && rm -rf /tmp/fftw-3.3.10

# Eigen (only headers), libyaml, libsamplerate and TagLib
FROM base AS small
RUN mkdir -p /opt/deps/include /opt/deps/lib/pkgconfig && \
    curl -fsSL --retry 5 https://gitlab.com/libeigen/eigen/-/archive/3.4.0/eigen-3.4.0.tar.gz | tar xz --no-same-owner -C /tmp && \
    cp -r /tmp/eigen-3.4.0/Eigen /tmp/eigen-3.4.0/unsupported /opt/deps/include/ && \
    printf '%s\n' 'Name: Eigen3' 'Description: Linear algebra' 'Version: 3.4.0' 'Cflags: -I/opt/deps/include' \
      > /opt/deps/lib/pkgconfig/eigen3.pc && rm -rf /tmp/eigen-3.4.0
RUN curl -fsSL --retry 5 https://github.com/yaml/libyaml/releases/download/0.2.5/yaml-0.2.5.tar.gz | tar xz --no-same-owner -C /tmp && \
    cd /tmp/yaml-0.2.5 && \
    ./configure --host=x86_64-w64-mingw32 --prefix=/opt/deps --enable-static --disable-shared && \
    make -j"$(nproc)" && make install && rm -rf /tmp/yaml-0.2.5
RUN curl -fsSL --retry 5 https://github.com/libsndfile/libsamplerate/releases/download/0.2.2/libsamplerate-0.2.2.tar.xz | tar xJ --no-same-owner -C /tmp && \
    cd /tmp/libsamplerate-0.2.2 && \
    ./configure --host=x86_64-w64-mingw32 --prefix=/opt/deps --enable-static --disable-shared && \
    make -j"$(nproc)" && make install && rm -rf /tmp/libsamplerate-0.2.2
RUN curl -fsSL --retry 5 https://taglib.org/releases/taglib-1.13.1.tar.gz | tar xz --no-same-owner -C /tmp && \
    cmake -S /tmp/taglib-1.13.1 -B /tmp/build -G Ninja -DCMAKE_TOOLCHAIN_FILE=/opt/toolchain.cmake \
      -DCMAKE_INSTALL_PREFIX=/opt/deps -DBUILD_SHARED_LIBS=OFF -DCMAKE_BUILD_TYPE=Release && \
    cmake --build /tmp/build && cmake --install /tmp/build && rm -rf /tmp/build /tmp/taglib-1.13.1

# FFmpeg 4: Essentia does not work with newer ones
FROM base AS ffmpeg
RUN curl -fsSL --retry 5 https://ffmpeg.org/releases/ffmpeg-4.4.4.tar.xz | tar xJ --no-same-owner -C /tmp && \
    cd /tmp/ffmpeg-4.4.4 && \
    ./configure --arch=x86_64 --target-os=mingw32 --cross-prefix=x86_64-w64-mingw32- --prefix=/opt/deps \
      --enable-static --disable-shared --disable-programs --disable-doc \
      --disable-avdevice --disable-postproc --disable-avfilter --disable-network --disable-encoders \
      --disable-muxers --disable-bsfs --disable-devices --disable-filters --enable-small && \
    make -j"$(nproc)" && make install && rm -rf /tmp/ffmpeg-4.4.4

FROM base AS chromaprint
COPY --from=fftw /opt/deps /opt/deps
RUN curl -fsSL --retry 5 https://github.com/acoustid/chromaprint/releases/download/v1.5.1/chromaprint-1.5.1.tar.gz | tar xz --no-same-owner -C /tmp && \
    cmake -S /tmp/chromaprint-1.5.1 -B /tmp/build -G Ninja -DCMAKE_TOOLCHAIN_FILE=/opt/toolchain.cmake \
      -DCMAKE_PREFIX_PATH=/opt/deps -DCMAKE_INSTALL_PREFIX=/opt/deps -DBUILD_SHARED_LIBS=OFF \
      -DBUILD_TOOLS=OFF -DBUILD_TESTS=OFF -DFFT_LIB=fftw3f -DFFTW3_DIR=/opt/deps -DCMAKE_BUILD_TYPE=Release && \
    cmake --build /tmp/build && cmake --install /tmp/build && rm -rf /tmp/build /tmp/chromaprint-1.5.1

# Essentia, the same commit as in nix/common.nix, as essentia.dll with the
# libraries above in it.
# - C++14: C++17's std::byte clashes with the one in the Windows headers
# - --export-all-symbols: a DLL offers only functions that are marked for it,
#   and Essentia marks none. Without this, mesh-cue cannot be linked.
FROM base AS essentia
COPY --from=small /opt/deps /opt/deps
COPY --from=ffmpeg /opt/deps /opt/deps
COPY --from=chromaprint /opt/deps /opt/deps
RUN mkdir /tmp/essentia && cd /tmp/essentia && git init -q && \
    git fetch -q --depth 1 https://github.com/MTG/essentia.git 17484ff0256169f14a959d62aa89a1463fead13f && \
    git checkout -q FETCH_HEAD && \
    export CC=x86_64-w64-mingw32-gcc CXX=x86_64-w64-mingw32-g++ AR=x86_64-w64-mingw32-ar RANLIB=x86_64-w64-mingw32-ranlib \
      CFLAGS="-D_USE_MATH_DEFINES" \
      CXXFLAGS="-std=c++14 -D_USE_MATH_DEFINES -DTAGLIB_STATIC -DCHROMAPRINT_NODLL" \
      LDFLAGS="-L/opt/deps/lib -lfftw3f -Wl,--export-all-symbols -static-libgcc -static-libstdc++" && \
    python3 waf configure --prefix=/opt/deps --cross-compile-mingw32 --pkg-config-path=/opt/deps/lib/pkgconfig --fft=FFTW && \
    python3 waf build -j"$(nproc)" && python3 waf install && \
    ln -sf essentia.dll.a /opt/deps/lib/libessentia.dll.a && \
    ln -sf essentia.dll.a /opt/deps/lib/libessentia.a && \
    ls -l /opt/deps/lib /opt/deps/lib/pkgconfig && test -f /opt/deps/lib/pkgconfig/essentia.pc && \
    rm -rf /tmp/essentia

FROM base AS stems
COPY --from=shader-tools /out /
COPY packaging/stems-cpp /stems-cpp
RUN GLSLC=/opt/glslc VULKAN_HEADERS=/opt/vulkan-headers SPIRV_HEADERS=/opt/spirv-headers \
      /stems-cpp/build.sh windows /tmp/stems-cpp /opt/stems-cpp && rm -rf /tmp/stems-cpp

# ONNX Runtime for ML analysis, from Microsoft
FROM base AS onnxruntime
RUN mkdir /opt/onnxruntime && \
    curl -fsSL --retry 5 -o /tmp/ort.zip https://github.com/microsoft/onnxruntime/releases/download/v1.32.0/onnxruntime-win-x64-1.32.0.zip && \
    unzip -q /tmp/ort.zip -d /tmp && cp /tmp/onnxruntime-win-x64-1.32.0/lib/onnxruntime.dll /opt/onnxruntime/

# Rust last: a new version then leaves everything above as it is
FROM base
LABEL org.opencontainers.image.title="Mesh build environment (Windows)" \
      org.opencontainers.image.description="Only for building Mesh, nothing to install. The programs are under Releases."
COPY --from=essentia /opt/deps /opt/deps
COPY --from=stems /opt/stems-cpp /opt/stems-cpp
COPY --from=onnxruntime /opt/onnxruntime /opt/onnxruntime
# For programs that run during the build. Down here, so that adding something
# leaves the libraries as they are.
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends libssl-dev && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo USE_TENSORFLOW=0 PATH=/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
COPY rust-toolchain.toml /tmp/rust-toolchain.toml
RUN version=$(sed -n 's/^channel = "\(.*\)"/\1/p' /tmp/rust-toolchain.toml) && \
    curl --proto '=https' -fsSL --retry 5 https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$version" --target x86_64-pc-windows-gnu
