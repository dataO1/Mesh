{
  description = "Mesh - DJ Player and Cue Software";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nn-tilde = {
      url = "github:acids-ircam/nn_tilde";
      flake = false;
    };
    demucs-onnx = {
      url = "github:sevagh/demucs.onnx";
      flake = false;
    };

    # Some things stay at the versions that are known to work, `nix flake
    # update` does not move them:
    # - The Orange Pi's kernel. Newer board support has another vendor kernel,
    #   without the Panthor driver that Mesa needs for the graphics chip.
    # - The compiler of the separation engine's shaders. A newer one turns on
    #   more ways to calculate, which have to be tried on real cards first.
    # - The tools that make models (nix/apps/convert-*.nix).
    nixpkgs-pinned.url = "github:NixOS/nixpkgs/cad22e7d996aea55ecab064e84834289143e44a0";

    # Orange Pi 5 / RK3588 board support for embedded NixOS
    nixos-rk3588 = {
      url = "github:gnull/nixos-rk3588/afd1e1db0933edbc6cdebda444f3c4a2ba91e32d";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, nixpkgs-pinned, flake-utils, rust-overlay, nn-tilde, demucs-onnx, nixos-rk3588 }:
    let
      # =====================================================================
      # Embedded NixOS configuration (Orange Pi 5)
      # =====================================================================
      # Built natively on aarch64 by GitHub Actions ARM runner.
      # Standard NixOS packages come from cache.nixos.org (aarch64-linux).
      # Custom packages (mesh-player, essentia) are built by CI and hosted
      # on GitHub Pages as a binary cache. The SD image is uploaded to
      # GitHub Releases with hash-based deduplication.

      # Centralized version — read once, used by both per-system and embedded outputs
      meshVersion = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;

      # The Rust version in rust-toolchain.toml, which every build uses
      rustToolchainFor = pkgs: pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      rustPlatformFor = pkgs:
        let toolchain = rustToolchainFor pkgs;
        in pkgs.makeRustPlatform { cargo = toolchain; rustc = toolchain; };

      # Native aarch64 pkgs for the vendor kernel (used by nixos-rk3588 board module)
      embeddedKernelPkgs = import nixpkgs-pinned {
        system = "aarch64-linux";
      };

      embeddedOutputs = {
        # NixOS system configuration for the Orange Pi 5
        # No buildPlatform override — defaults to the evaluating machine's arch:
        #   aarch64 CI runner → native build
        #   x86_64 dev machine → needs binfmt or --builders (not recommended, use CI)
        nixosConfigurations.mesh-embedded = nixpkgs.lib.nixosSystem {
          # The rk3588 board modules require these specialArgs:
          #   pkgsKernel — nixpkgs instance for building the vendor kernel
          #   nixpkgs    — path to nixpkgs source (for sd-image module import)
          specialArgs.rk3588 = {
            pkgsKernel = embeddedKernelPkgs;
            inherit nixpkgs;
          };
          modules = [
            # Board support: kernel, bootloader, device tree (split into core + sd-image)
            nixos-rk3588.nixosModules.boards.orangepi5.core
            nixos-rk3588.nixosModules.boards.orangepi5.sd-image

            # Target platform (buildPlatform defaults to host — native build)
            {
              nixpkgs.hostPlatform.system = "aarch64-linux";
              nixpkgs.overlays = [ (import rust-overlay) ];
            }

            # Mesh embedded configuration
            ./nix/embedded/configuration.nix

            # Embed U-Boot in the SD image so the board boots without SPI NOR flash.
            # Prebuilt binaries extracted from official Orange Pi Debian v1.1.8.
            # https://opensource.rock-chips.com/wiki_Boot_option
            ({ pkgs, ... }:
              let uboot = pkgs.callPackage ./nix/embedded/u-boot-orangepi5 {};
              in {
                sdImage.postBuildCommands = ''
                  dd if=${uboot}/idbloader.img of=$img seek=64 conv=notrunc
                  dd if=${uboot}/u-boot.itb of=$img seek=16384 conv=notrunc
                '';
              })

            # Build mesh-player from the NixOS module system's own pkgs
            # (native aarch64 on CI, no separate cross-compilation pkgs needed)
            ({ pkgs, ... }:
              let common = import ./nix/common.nix { inherit pkgs; };
              in {
                services.mesh-embedded.package = import ./nix/packages/mesh-player.nix {
                  inherit pkgs common;
                  rustPlatform = rustPlatformFor pkgs;
                  version = meshVersion;
                  src = self;
                };
              })
          ];
        };

        # SD card image — built natively on aarch64 CI runner
        # Usage (CI): nix build .#packages.aarch64-linux.sdImage
        packages.aarch64-linux.sdImage =
          self.nixosConfigurations.mesh-embedded.config.system.build.sdImage;
      };
    in
    # Deep merge per-system outputs (packages, devShells, apps) with
    # top-level outputs (nixosConfigurations, sdImage).
    # recursiveUpdate needed because both sides produce packages.aarch64-linux.*
    nixpkgs.lib.recursiveUpdate (flake-utils.lib.eachDefaultSystem (system:
      let
        # Also for the tools that make models: they need its Python 3.11, and the
        # models must come out the same
        pkgsPinned = import nixpkgs-pinned { inherit system; };
        overlays = [
          (import rust-overlay)
          # Only for the separation engine (nix/packages/stems-cpp.nix)
          (final: prev: { shaderc-pinned = pkgsPinned.shaderc; })
        ];
        pkgs = import nixpkgs { inherit system overlays; };

        # meshVersion is defined in the outer let block (line 39) and visible here.
        # All Nix packages inherit it; no manual sync needed on version bumps.

        # Rust toolchain
        rustToolchain = (rustToolchainFor pkgs).override {
          extensions = [ "rust-src" "rust-analyzer" ];
        };

        # Import shared common definitions
        common = import ./nix/common.nix { inherit pkgs; };

        # =======================================================================
        # Packages
        # =======================================================================

        # Native Rust build (Linux/NixOS) — full (mesh-player + mesh-cue)
        meshBuild = import ./nix/packages/mesh-build.nix {
          inherit pkgs common;
          rustPlatform = rustPlatformFor pkgs;
          version = meshVersion;
          src = ./.;
        };

        # mesh-player only (no mesh-cue/ONNX deps). On aarch64 it is the very
        # package of the Orange Pi, which the release puts into the binary cache.
        meshPlayer = if system == "aarch64-linux"
          then self.nixosConfigurations.mesh-embedded.config.services.mesh-embedded.package
          else import ./nix/packages/mesh-player.nix {
          inherit pkgs common;
          rustPlatform = rustPlatformFor pkgs;
          version = meshVersion;
          src = ./.;
        };

        # nn~ Pure Data external for neural audio effects
        nnTilde = import ./nix/packages/nn-tilde.nix {
          inherit (pkgsPinned) lib stdenv llvmPackages fetchFromGitHub cmake puredata libtorch-bin curl patchelf;
        };

        # =======================================================================
        # Apps (container-based builds for portability)
        # =======================================================================

        # The packages for Linux (.deb, runs on every system since glibc 2.35)
        # and Windows (.zip) are built in containers, see packaging/container.sh
        containerApp = name: command: pkgs.writeShellApplication {
          inherit name;
          runtimeInputs = [ pkgs.podman pkgs.coreutils ];
          text = ''
            if [[ ! -x packaging/container.sh ]]; then
              echo "Run this in Mesh's folder" >&2
              exit 1
            fi
            exec packaging/container.sh ${command}
          '';
        };
        buildDebApp = containerApp "build-deb" "linux packaging/build-linux.sh";
        buildWindowsApp = containerApp "build-windows" "windows packaging/build-windows.sh";

        # ONNX model conversion (Demucs PyTorch → ONNX)
        convertModelApp = import ./nix/apps/convert-model.nix {
          pkgs = pkgsPinned;
          inherit demucs-onnx;
        };

        # ML classification head conversion (Essentia TF → ONNX)
        convertMlModelApp = import ./nix/apps/convert-ml-model.nix {
          pkgs = pkgsPinned;
        };

        # Beat This! model conversion (PyTorch → ONNX)
        convertBeatModelApp = import ./nix/apps/convert-beat-model.nix {
          pkgs = pkgsPinned;
        };

        # MuQ-MuLan ONNX export spike (Phase 2 of embedding-models research)
        convertMuqMulanApp = import ./nix/apps/convert-muq-mulan-model.nix {
          pkgs = pkgsPinned;
        };

        # Derive intensity-axis variants from MuQ-MuLan's text tower
        # (text-anchored linear-probe aggression replacement).
        deriveAggressionAxesApp = import ./nix/apps/derive-aggression-axes.nix {
          pkgs = pkgsPinned;
        };

        # LLM-based per-track intensity grading (Audio Flamingo 3) for
        # building track-level priors. Dev-side only — never bundled.
        gradeTracksApp = import ./nix/apps/grade-tracks.nix {
          pkgs = pkgsPinned;
        };

        # Build nn~ Pure Data external for neural audio effects
        buildNnTildeApp = import ./nix/apps/build-nn-tilde.nix {
          pkgs = pkgsPinned;
          nn-tilde = nnTilde;
        };

        # Embedded: one-time CI setup (keypair, secrets, Pages)
        embeddedSetupApp = import ./nix/apps/embedded-setup.nix {
          inherit pkgs;
        };

        # Embedded: download and flash NixOS SD image for Orange Pi 5
        embeddedFlashApp = import ./nix/apps/embedded-flash.nix {
          inherit pkgs;
        };

        # BPM accuracy report (export DB + scrape Beatport + comparison)
        bpmReportApp = import ./nix/apps/bpm-report.nix {
          pkgs = pkgsPinned;
        };

        # Generates stems (CUDA, so unfree packages only for this one)
        audioCpp = import ./nix/packages/audio-cpp.nix {
          pkgs = import nixpkgs { inherit system; config.allowUnfree = true; };
        };
        stemLab = import ./nix/apps/stem-lab.nix { inherit pkgs; audio-cpp = audioCpp; };

        # =======================================================================
        # Development Shell
        # =======================================================================

        devShell = import ./nix/devshell.nix {
          inherit pkgs common rustToolchain;
        };

        # ML/spike devshell — vLLM + transformers stack for spike/track-grading/.
        # Auto-bootstraps the venv at ~/.cache/mesh-spike/vllm-env on entry,
        # patchelf's bundled triton ELFs for NixOS, applies the MF rote_timestamps
        # patch, and exports the LD_LIBRARY_PATH / TRITON_LIBCUDA_PATH env vars
        # the serve scripts need. Enter with: nix develop .#mlspike
        mlspikeShell = import ./nix/devshell-mlspike.nix {
          pkgs = pkgsPinned;
        };

      in
      {
        # Export packages
        packages = {
          mesh-build = meshBuild;
          mesh-player = meshPlayer;
          nn-tilde = nnTilde;
          stems-cpp = common.stemsCpp;
          default = meshBuild;
        } // pkgs.lib.optionalAttrs (system == "x86_64-linux") {
          # Experiments with stems, see documents/stem-processing-research.md
          audio-cpp = audioCpp;
        };

        devShells.default = devShell;
        devShells.mlspike = mlspikeShell;
        devShells.stemlab = stemLab.shell;

        # For CI/CD or quick checks
        checks = {
          format = pkgs.runCommand "check-format" {
            nativeBuildInputs = [ rustToolchain ];
          } ''
            cd ${./.}
            cargo fmt --check
            touch $out
          '';
        };

        # =================================================================
        # Runnable apps — `nix run .#<name>`
        #
        # Release workflow (version is read from Cargo.toml automatically):
        #   1. Edit [workspace.package] version in Cargo.toml
        #   2. Update CHANGELOG.md
        #   3. Commit, tag, push:
        #        git add -A && git commit -m "release: vX.Y.Z"
        #        git tag vX.Y.Z && git push && git push --tags
        #   4. CI builds all artifacts and publishes the release
        #
        # Manual builds (CI does these automatically on tag push):
        #   nix run .#build-deb          → dist/deb/mesh-{player,cue}_amd64.deb
        #   nix run .#build-windows      → dist/windows/mesh-{player,cue}_win.zip
        #
        # Model conversion (CI syncs to 'models' release on tag push):
        #   nix run .#convert-model      → models/htdemucs.onnx (Demucs stem separation)
        #   nix run .#convert-model -- htdemucs_ft ./models  (fine-tuned variant)
        #   nix run .#convert-ml-model   → models/genre_discogs400-*.onnx (genre head)
        #   nix run .#convert-beat-model → models/beat_this_small.onnx (beat detection)
        #
        # Embedded (Orange Pi 5):
        #   nix run .#embedded-setup     — one-time CI keypair + secrets setup
        #   nix run .#embedded-flash     — download + flash SD image to card
        #
        # Utilities:
        #   nix run .#build-nn-tilde     — build nn~ PureData external
        #   nix run .#bpm-report         — BPM accuracy report vs Beatport
        # =================================================================
        apps = {
          # Container build: Ubuntu 22.04, glibc 2.35
          build-deb = {
            type = "app";
            program = "${buildDebApp}/bin/build-deb";
          };
          # Container build: MinGW-w64 cross-compilation
          build-windows = {
            type = "app";
            program = "${buildWindowsApp}/bin/build-windows";
          };
          # Demucs PyTorch → ONNX (htdemucs, htdemucs_ft, htdemucs_6s)
          convert-model = {
            type = "app";
            program = "${convertModelApp}/bin/convert-model";
          };
          # Essentia TF classification head → ONNX (genre_discogs400)
          convert-ml-model = {
            type = "app";
            program = "${convertMlModelApp}/bin/convert-ml-model";
          };
          # Beat This! PyTorch → ONNX (small or final checkpoint)
          convert-beat-model = {
            type = "app";
            program = "${convertBeatModelApp}/bin/convert-beat-model";
          };
          # MuQ-MuLan PyTorch → ONNX spike (audio tower only, Phase 2)
          # Auto-detects CUDA; flags: --cpu | --gpu | --audio FILE | --skip-bench
          convert-muq-mulan-model = {
            type = "app";
            program = "${convertMuqMulanApp}/bin/convert-muq-mulan-model";
          };
          # MuQ-MuLan text-tower polar-prompt intensity-axis variants
          # (writes one JSON per variant under ./models/aggression-axes/)
          derive-aggression-axes = {
            type = "app";
            program = "${deriveAggressionAxesApp}/bin/derive-aggression-axes";
          };
          # LLM (Audio Flamingo 3) grading of every track for track-level priors
          grade-tracks = {
            type = "app";
            program = "${gradeTracksApp}/bin/grade-tracks";
          };
          # nn~ PureData external (neural audio effects)
          build-nn-tilde = {
            type = "app";
            program = "${buildNnTildeApp}/bin/build-nn-tilde";
          };
          # One-time: generate cache signing keypair + configure GitHub secrets
          embedded-setup = {
            type = "app";
            program = "${embeddedSetupApp}/bin/embedded-setup";
          };
          # Download SD image from GitHub Releases + flash to SD card
          embedded-flash = {
            type = "app";
            program = "${embeddedFlashApp}/bin/embedded-flash";
          };
          # Generated stems, stem search, key tests (x86_64 with an Nvidia card)
          stem-lab = {
            type = "app";
            program = "${stemLab.app}/bin/stem-lab";
          };
          # Export DB, scrape Beatport, generate BPM comparison report
          bpm-report = {
            type = "app";
            program = "${bpmReportApp}/bin/bpm-report";
          };
        };
      }
    )) embeddedOutputs;
}
