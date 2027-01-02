# audio.cpp with Magenta RealTime 3: generates a bass, drum or "other" stem
# for a track. Only for the experiments of `nix run .#stem-lab`.
#
# Built with CUDA: its Vulkan backend works too, but took 126 s for 20 s of
# audio on an RTX 5090 laptop card.
{ pkgs, cudaArchitectures ? "120" }:

let
  cuda = pkgs.cudaPackages;
in
cuda.backendStdenv.mkDerivation {
  pname = "audio-cpp";
  version = "0.9.9";

  src = pkgs.fetchFromGitHub {
    owner = "0xShug0";
    repo = "audio.cpp";
    rev = "488cdc6f4b2e16ce01f000c5d93e717e70c0ff76";
    hash = "sha256-SAgLUJJHoQP+RjxI1x7L4Ky0PEVZBaYww4UcX4iONfs=";
  };

  nativeBuildInputs = [ pkgs.cmake pkgs.ninja pkgs.python3 cuda.cuda_nvcc pkgs.autoAddDriverRunpath ];
  buildInputs = [ cuda.cuda_cudart cuda.libcublas cuda.cudnn cuda.libcufft cuda.libcusparse ];

  cmakeFlags = [
    "-DCMAKE_BUILD_TYPE=Release"
    "-DENGINE_ENABLE_CUDA=ON"
    "-DCMAKE_CUDA_ARCHITECTURES=${cudaArchitectures}"
    "-DENGINE_ENABLE_NATIVE_CPU=OFF"
    "-DAUDIOCPP_DEPLOYMENT_BUILD=ON"
    "-DAUDIOCPP_MODEL_SET=custom"
    "-DAUDIOCPP_MODELS=magenta_realtime_3"
  ];
  ninjaFlags = [ "audiocpp_cli" ];

  installPhase = ''
    runHook preInstall
    install -Dm755 bin/audiocpp_cli $out/bin/audiocpp_cli
    install -Dm644 ../LICENSE $out/share/licenses/audio-cpp/LICENSE
    runHook postInstall
  '';

  meta = with pkgs.lib; {
    description = "Audio model inference on ggml";
    homepage = "https://github.com/0xShug0/audio.cpp";
    license = licenses.asl20;
    platforms = [ "x86_64-linux" ];
  };
}
