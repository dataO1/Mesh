"""The tiny model mesh-cue checks the graphics card with.

Random weights, but the same steps as the High quality model.

    python make_probe.py ../../crates/mesh-cue/src/separation/gpu_probe.gguf
"""
import sys

import numpy as np
from gguf import GGMLQuantizationType, GGUFWriter

BANDS = [16, 16, 33]
DIM, HEADS, DIM_HEAD, HIDDEN = 16, 2, 8, 32


def main(dst):
    rng = np.random.default_rng(1)
    weights = {}

    def linear(name, inputs, outputs, bias=True, suffix=".weight"):
        weights[name + suffix] = rng.standard_normal((outputs, inputs)) / np.sqrt(inputs)
        if bias:
            weights[name + ".bias"] = 0.1 * rng.standard_normal(outputs)

    for axis in ("time", "freq"):
        base = f"layer.0.{axis}.0."
        weights[base + "attn_norm"] = np.ones(DIM)
        linear(base + "qkv", DIM, 3 * HEADS * DIM_HEAD, bias=False, suffix="")
        linear(base + "gate", DIM, HEADS)
        linear(base + "out", HEADS * DIM_HEAD, DIM, bias=False, suffix="")
        weights[base + "ff_norm"] = np.ones(DIM)
        linear(base + "ff1", DIM, 4 * DIM)
        linear(base + "ff2", 4 * DIM, DIM)
    weights["final_norm"] = np.ones(DIM)
    for band, bins in enumerate(BANDS):
        size = bins * 4
        weights[f"band.{band}.norm"] = np.ones(size)
        linear(f"band.{band}", size, DIM)
        linear(f"mask.0.{band}.0", DIM, HIDDEN)
        linear(f"mask.0.{band}.1", HIDDEN, 2 * size)

    w = GGUFWriter(dst, "bs_roformer")
    w.add_string("stems.model", "mesh_gpu_probe")
    w.add_array("stems.sources", ["probe"])
    w.add_uint32("stems.samplerate", 44100)
    w.add_uint32("stems.audio_channels", 2)
    numbers = dict(dim=DIM, depth=1, time_transformer_depth=1, freq_transformer_depth=1, heads=HEADS,
                   dim_head=DIM_HEAD, mask_layers=2, stft_n_fft=128, stft_hop_length=32,
                   chunk_size=8192, num_overlap=2)
    for k, v in numbers.items():
        w.add_uint32("roformer." + k, v)
    w.add_bool("roformer.stft_normalized", False)
    w.add_bool("roformer.zero_dc", True)
    w.add_float32("roformer.rope_theta", 10000.0)
    w.add_array("roformer.band_sizes", BANDS)
    w.add_array("roformer.band_freqs", list(range(sum(BANDS))))
    for name, a in weights.items():
        a = np.ascontiguousarray(a)
        if a.ndim == 2:
            w.add_tensor(name, a.astype(np.float16), raw_dtype=GGMLQuantizationType.F16)
        else:
            w.add_tensor(name, a.astype(np.float32))
    w.write_header_to_file()
    w.write_kv_data_to_file()
    w.write_tensors_to_file()
    w.close()


if __name__ == "__main__":
    main(sys.argv[1])
