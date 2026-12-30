#!/usr/bin/env bash
# Runs mesh-cue's tests with the libraries of the Linux package:
#
#   packaging/container.sh linux packaging/test-cue.sh
source /project/packaging/prepare-source.sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
export ORT_DYLIB_PATH=/opt/onnxruntime/libonnxruntime.so MESH_STEMS_DIR=/opt/stems-cpp

cargo test -p mesh-cue --features load-dynamic

# GitHub's machines have no graphics card. Mesa's software Vulkan device runs
# the same shaders, only slower.
echo "==> Separation on a Vulkan device"
export VK_DRIVER_FILES=$(ls /usr/share/vulkan/icd.d/lvp_icd.*json) VK_ICD_FILENAMES=$(ls /usr/share/vulkan/icd.d/lvp_icd.*json)
export GGML_VK_VISIBLE_DEVICES=0 MESH_TEST_GPU=1
# Mesa's software device calculates wrong with matrix instructions, which it
# has since 26.3. The app's own check notices it.
export GGML_VK_DISABLE_COOPMAT=1
cargo test -p mesh-cue --features load-dynamic --lib separation::engine -- --nocapture
