"""Mesh's High quality model (BS-Roformer SW) from ONNX to a stems.cpp GGUF.

Same weights, 16 bit like in the ONNX file; norms and biases are stored as
32-bit numbers, which the engine needs. No accuracy is lost.

    pip install numpy==2.6.0 onnx==1.24.0 gguf==0.19.0
    python roformer_onnx_to_gguf.py bs_roformer_sw_6stem_13s_fp16.onnx out.gguf
"""
import re
import sys

import numpy as np
import onnx
from gguf import GGMLQuantizationType, GGUFWriter
from onnx import numpy_helper

BANDS = [2] * 24 + [4] * 12 + [12] * 8 + [24] * 8 + [48] * 8 + [128, 129]
GROUPS = [24, 12, 8, 8, 8, 1, 1]
SOURCES = ["bass", "drums", "other", "vocals", "guitar", "piano"]


def main(src, dst):
    graph = onnx.load(src).graph
    init = {t.name: numpy_helper.to_array(t) for t in graph.initializer}
    out = {}
    names = {"to_qkv": "qkv", "to_gates": "gate", "to_out/to_out.0": "out"}
    ff = {"net.1": "ff1", "net.4": "ff2"}

    for name, value in init.items():
        m = re.match(r"m\.layers\.(\d+)\.([01])\.(.+)$", name)
        if not m:
            continue
        base = f"layer.{m[1]}.{'time' if m[2] == '0' else 'freq'}.0."
        rest = m[3]
        if rest.endswith("0.0.norm.gamma"):
            out[base + "attn_norm"] = value
        elif rest.endswith("net.0.gamma"):
            out[base + "ff_norm"] = value
        elif rest.endswith("to_gates.bias"):
            out[base + "gate.bias"] = value
        elif rest.endswith("net.1.bias"):
            out[base + "ff1.bias"] = value
        elif rest.endswith("net.4.bias"):
            out[base + "ff2.bias"] = value
        else:
            raise SystemExit(f"unknown weight {name}")

    for node in graph.node:
        m = re.match(r"/layers\.(\d+)\.([01])/.*?(to_qkv|to_gates|to_out/to_out\.0|net\.1|net\.4)/MatMul$", node.name)
        if not m:
            continue
        weights = [init[i] for i in node.input if i in init]
        assert len(weights) == 1, node.name
        base = f"layer.{m[1]}.{'time' if m[2] == '0' else 'freq'}.0."
        key = names[m[3]] if m[3] in names else ff[m[3]]
        if key not in ("qkv", "out"):
            key += ".weight"
        out[base + key] = weights[0].T

    # Band split norms are anonymous, their node names carry the group
    norms = {}
    for node in graph.node:
        m = re.match(r"/gbs/Mul_(\d+)$", node.name)
        if m and int(m[1]) % 2 == 1:
            norms[int(m[1]) // 2] = next(init[i] for i in node.input if i in init)
    assert sorted(norms) == list(range(len(GROUPS))), sorted(norms)

    out["final_norm"] = init["m.final_norm.gamma"]
    band = 0
    for group, count in enumerate(GROUPS):
        for i in range(count):
            size = BANDS[band] * 4
            weight = init[f"gbs.weights.{group}"][i]
            assert weight.shape == (size, 256), weight.shape
            # The ONNX file stores the norm's factors times sqrt(size)
            out[f"band.{band}.norm"] = norms[group][i].astype(np.float32) / np.sqrt(size)
            out[f"band.{band}.weight"] = weight.T
            out[f"band.{band}.bias"] = init[f"gbs.biases.{group}"][i].reshape(-1)
            for s in range(len(SOURCES)):
                for k in (0, 1):
                    w = init[f"gme.w{k + 1}.{group}"][s, i]
                    b = init[f"gme.b{k + 1}.{group}"][s, i]
                    out[f"mask.{s}.{band}.{k}.weight"] = w.T
                    out[f"mask.{s}.{band}.{k}.bias"] = b.reshape(-1)
            band += 1
    expected = 12 * 2 * 10 + 1 + 62 * 3 + 6 * 62 * 4
    assert band == 62 and len(out) == expected, (len(out), expected)

    w = GGUFWriter(dst, "bs_roformer")
    w.add_name("BS-Roformer SW")
    w.add_string("stems.model", "bs_roformer_sw")
    w.add_array("stems.sources", SOURCES)
    w.add_uint32("stems.samplerate", 44100)
    w.add_uint32("stems.audio_channels", 2)
    numbers = dict(dim=256, depth=12, time_transformer_depth=1, freq_transformer_depth=1,
                   heads=8, dim_head=64, mask_layers=2, stft_n_fft=2048, stft_hop_length=512,
                   chunk_size=588800, num_overlap=2)
    for k, v in numbers.items():
        w.add_uint32("roformer." + k, v)
    w.add_bool("roformer.stft_normalized", False)
    w.add_bool("roformer.zero_dc", True)
    w.add_float32("roformer.rope_theta", 10000.0)
    w.add_array("roformer.band_sizes", BANDS)
    w.add_array("roformer.band_freqs", list(range(1025)))
    for name, a in out.items():
        a = np.ascontiguousarray(a)
        if a.ndim == 2:
            w.add_tensor(name, a.astype(np.float16), raw_dtype=GGMLQuantizationType.F16)
        else:
            w.add_tensor(name, a.astype(np.float32))
    w.write_header_to_file()
    w.write_kv_data_to_file()
    w.write_tensors_to_file()
    w.close()
    print(f"{len(out)} tensors, {sum(a.size for a in out.values()) / 1e6:.1f} million values -> {dst}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
