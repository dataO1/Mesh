# Common definitions shared across all Nix expressions
# Includes: Essentia library, runtime inputs, build inputs, source filters
{ pkgs }:

let
  # Build Essentia library from source (nixpkgs only has binary extractor)
  # Required for mesh-cue's essentia-rs bindings
  # Using master branch for Python 3.12+ compatibility (WAF updates)
  essentia = pkgs.stdenv.mkDerivation rec {
    pname = "essentia";
    version = "2.1_beta6-dev";

    src = pkgs.fetchFromGitHub {
      owner = "MTG";
      repo = "essentia";
      rev = "17484ff0256169f14a959d62aa89a1463fead13f";
      hash = "sha256-q+TI03Y5Mw9W+ZNE8I1fEWvn3hjRyaxb7M6ZgntA8RA=";
    };

    nativeBuildInputs = with pkgs; [
      python3
      pkg-config
    ];

    buildInputs = with pkgs; [
      eigen
      fftwFloat
      taglib
      chromaprint
      libsamplerate
      libyaml
      ffmpeg_4-headless  # Headless: no SDL/GUI deps (~700MB smaller closure)
      zlib      # Required for linking
    ];

    configurePhase = ''
      runHook preConfigure
      python3 waf configure \
        --prefix=$out \
        --mode=release
      runHook postConfigure
    '';

    buildPhase = ''
      runHook preBuild
      python3 waf build -j $NIX_BUILD_CORES
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      python3 waf install
      runHook postInstall
    '';

    meta = with pkgs.lib; {
      description = "Audio analysis and audio-based music information retrieval library";
      homepage = "https://essentia.upf.edu/";
      license = licenses.agpl3Plus;
      platforms = platforms.linux;
    };
  };

  # Runtime dependencies for development and builds
  runtimeInputs = with pkgs; [
    # Core runtime (C++ stdlib needed by many deps)
    stdenv.cc.cc.lib  # libstdc++.so.6

    # Audio (libjack2 = client library only, no Python/FireWire bloat)
    libjack2
    alsa-lib
    pipewire

    # GUI (iced dependencies)
    wayland
    libxkbcommon
    libx11
    libxcursor
    libxrandr
    libxi
    libxcb
    vulkan-loader
    libGL

    # HID device support (hidapi links libudev for device enumeration)
    systemdLibs  # provides libudev.so

    # FFmpeg transitive deps (Essentia → FFmpeg → libopenmpt → mpg123)
    # Needed in LD_LIBRARY_PATH for procspawn subprocess to resolve symbols
    libopenmpt
    mpg123

    # Misc
    openssl
  ];

  # Build-time only dependencies
  buildOnlyInputs = with pkgs; [
    glibc.dev    # Headers for cc-rs crates
    # X11 development files
    libx11.dev
    libxcb.dev
    # HID device support (hidapi needs libudev.h and libudev.pc)
    systemdLibs.dev
    pkg-config
  ];

  # Combined build inputs
  buildInputs = runtimeInputs ++ buildOnlyInputs;

  # Library paths for runtime
  libraryPath = pkgs.lib.makeLibraryPath runtimeInputs;

  # Essentia dependencies (needed for both essentia build and mesh builds)
  # Includes FFmpeg's transitive deps (libopenmpt, mpg123) that must be
  # in the binary's RUNPATH for the procspawn subprocess to find them.
  # Without these, the subprocess may fail with symbol lookup errors
  # (e.g., mpg123_open_handle64) since DT_RUNPATH doesn't propagate
  # transitively like the deprecated DT_RPATH does.
  essentiaDeps = with pkgs; [
    eigen
    fftwFloat
    taglib
    chromaprint
    libsamplerate
    libyaml
    ffmpeg_4-headless
    libopenmpt     # FFmpeg → libopenmpt (tracker audio format support)
    mpg123         # libopenmpt → mpg123 (MPEG audio decoding)
    zlib
  ];

  # Checksums of the libraries Cargo.lock takes from git, to change with them.
  # Not `allowBuiltinFetchGit`: Nix would run git already to find out what to
  # install, and the updater of a device has no git.
  cargoGitHashes = {
    "clack-host-0.2.0" = "sha256-t0JKpMwzN8OJPw9vyNOoowCIPeVVB2orkmZMEEh+CDo=";
  };

  # Clang library that reads C headers for bindgen. libpd-sys has an older
  # bindgen, which cannot read unions with Clang 22 and newer.
  bindgenClang = pkgs.llvmPackages_21.libclang;
  bindgenEnv = {
    LIBCLANG_PATH = "${bindgenClang.lib}/lib";
    BINDGEN_EXTRA_CLANG_ARGS = "-isystem ${pkgs.glibc.dev}/include -isystem ${bindgenClang.lib}/lib/clang/${pkgs.lib.versions.major bindgenClang.version}/include";
  };

  # Stem separation engine for mesh-cue
  stemsCpp = import ./packages/stems-cpp.nix { inherit pkgs; };

in {
  inherit essentia stemsCpp bindgenEnv cargoGitHashes runtimeInputs buildOnlyInputs buildInputs libraryPath essentiaDeps;
}
