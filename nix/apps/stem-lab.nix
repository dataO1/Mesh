# Experiments with stems: generated stems, a search for fitting stems and key
# detection on stems. Results: documents/stem-processing-research.md
#
#   nix run .#stem-lab                    lists the commands
#   nix develop .#stemlab                 the same tools in a shell
#
# The scripts are read from scripts/stem-lab of the current folder, so a
# change needs no new build. Models are downloaded once into
# ~/.cache/mesh-stem-lab/models.
{ pkgs, audio-cpp }:

let
  python = pkgs.python3.override {
    packageOverrides = _: prev: {
      # The network in the COCOLA weights
      efficientnet-pytorch = prev.buildPythonPackage rec {
        pname = "efficientnet_pytorch";
        version = "0.7.1";
        format = "setuptools";
        src = prev.fetchPypi {
          inherit pname version;
          hash = "sha256-ALmyYe/85Z0tR6rirSOMKaKmUXVHD0Gtp+ysQ5t8HuE=";
        };
        dependencies = [ prev.torch ];
        doCheck = false;
      };
      # Key detection. Code MIT, weights CC BY-NC-SA: for comparisons only,
      # do not ship them with Mesh.
      keysh = prev.buildPythonPackage {
        pname = "keysh";
        version = "1.2.0";
        pyproject = true;
        src = pkgs.fetchFromGitHub {
          owner = "dmckean44";
          repo = "keysh";
          rev = "507df9db9c3366b768bef0aa21ef8f1f6f1e1979";
          hash = "sha256-kyNkH054a2zlJZno/5wspN9Ps8ZbCNSR1zsy/0OJaFc=";
        };
        build-system = [ prev.hatchling ];
        dependencies = with prev; [ numpy soundfile soxr librosa onnxruntime ];
        doCheck = false;
      };
    };
  };
  env = python.withPackages (ps: with ps; [
    numpy scipy soundfile librosa torch efficientnet-pytorch keysh
  ]);
in rec {
  tools = [ env audio-cpp pkgs.ffmpeg-headless pkgs.rubberband pkgs.curl pkgs.coreutils ];

  app = pkgs.writeShellApplication {
    name = "stem-lab";
    runtimeInputs = tools;
    text = ''
      if [[ ! -f scripts/stem-lab/lab.py ]]; then
        echo "Run this in Mesh's folder" >&2
        exit 1
      fi
      unset LD_LIBRARY_PATH PYTHONPATH
      exec python scripts/stem-lab/lab.py "$@"
    '';
  };

  shell = pkgs.mkShell { packages = tools; };
}
