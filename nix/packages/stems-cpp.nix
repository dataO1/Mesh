# Stem separation engine for mesh-cue: stems.cpp (ggml) with the Vulkan
# backend and one CPU backend per processor generation, loaded at runtime.
# The Debian and Windows packages build the same with
# packaging/stems-cpp/build.sh. Keep the commit in step.
{ pkgs }:

pkgs.stdenv.mkDerivation {
  pname = "stems-cpp";
  version = "0.1.10";

  src = pkgs.fetchFromGitHub {
    owner = "betweentwomidnights";
    repo = "stems.cpp";
    rev = "ca26fa9f61be1a747d5534abb53c2f8344bde26c";
    fetchSubmodules = true;
    hash = "sha256-gj9Du3bZmguN0nksbGx4Ve5yEgh1+XmQVWSDSBMaKB8=";
  };

  patches = [
    ../../packaging/stems-cpp/cpu-tiny-numbers.patch
    ../../packaging/stems-cpp/mingw.patch
    ../../packaging/stems-cpp/small-tensors.patch
    ../../packaging/stems-cpp/work-ahead.patch
  ];

  nativeBuildInputs = with pkgs; [ cmake ninja shaderc-pinned ];
  buildInputs = with pkgs; [ vulkan-headers vulkan-loader spirv-headers ];

  cmakeFlags = [
    "-DGGML_BACKEND_DL=ON"
    "-DGGML_CPU_ALL_VARIANTS=ON"
    "-DGGML_NATIVE=OFF"
    "-DGGML_OPENMP=OFF"
    "-DGGML_LLAMAFILE=ON"
    "-DSTEMS_VULKAN=ON"
    "-DSTEMS_BUILD_TOOLS=OFF"
    "-DBUILD_TESTING=OFF"
    # The parts are copied out of the build folder and find each other in
    # their own folder
    "-DCMAKE_BUILD_WITH_INSTALL_RPATH=ON"
    "-DCMAKE_INSTALL_RPATH=${"$"}ORIGIN;${pkgs.lib.makeLibraryPath [ pkgs.vulkan-loader pkgs.stdenv.cc.cc.lib ]}"
  ];

  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib
    cp -a bin/*.so bin/*.so.* $out/lib/
    install -Dm644 ../LICENSE $out/share/licenses/stems-cpp/LICENSE
    install -Dm644 ../ggml/LICENSE $out/share/licenses/stems-cpp/LICENSE-ggml
    runHook postInstall
  '';

  meta = with pkgs.lib; {
    description = "Stem separation on ggml";
    homepage = "https://github.com/betweentwomidnights/stems.cpp";
    license = licenses.mit;
    platforms = platforms.linux;
  };
}
