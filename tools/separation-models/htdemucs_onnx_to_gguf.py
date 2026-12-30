"""Mesh's Normal model (HTDemucs v4) from ONNX to a stems.cpp GGUF.

Same weights, 32 bit like in the ONNX file. The ONNX export renamed some of
them; their place in the graph (it lists nodes in the order they run) says
which ones they are.

    pip install numpy==2.6.0 onnx==1.24.0 gguf==0.19.0
    python htdemucs_onnx_to_gguf.py htdemucs.onnx out.gguf
"""
import re
import sys

import numpy as np
import onnx
from gguf import GGUFWriter
from onnx import numpy_helper


def original_weights(graph):
    """The weights under the names and in the shapes of the PyTorch model"""
    init = {t.name: numpy_helper.to_array(t) for t in graph.initializer}
    users = {}
    for node in graph.node:
        for name in node.input:
            users.setdefault(name, []).append(node)
    known = re.compile(r"(encoder|decoder|tencoder|tdecoder|crosstransformer|channel_|freq_emb)")
    out = {k: v for k, v in init.items() if known.match(k)}

    def put(name, value):
        assert name not in out, f"{name} found twice"
        out[name] = value

    norm = None    # name of the group norm the next factors and offsets belong to
    scale = None   # name of the layer scale that follows it
    for node in graph.node:
        weights = [n for n in node.input if n in init]
        named = [n for n in weights if known.match(n)]
        for n in named:
            if m := re.match(r"(.+\.dconv\.layers\.\d+)\.([03])\.weight$", n):
                norm = f"{m[1]}.{int(m[2]) + 1}"
                scale = f"{m[1]}.6.scale" if m[2] == "3" else None
            elif m := re.match(r"(crosstransformer\.layers(_t)?\.\d+)\.gamma_2\.scale$", n):
                norm, scale = f"{m[1]}.norm_out", None
        if named or not weights:
            continue
        value = init[weights[0]]
        if node.op_type in ("Mul", "Add") and norm and value.ndim == 2 and value.shape[1] == 1 and value.shape[0] > 1:
            if "unsqueeze" in weights[0]:
                put(scale, value[:, 0])
                scale = None
            elif node.op_type == "Mul":
                put(norm + ".weight", value[:, 0])
            else:
                put(norm + ".bias", value[:, 0])
                norm = None if scale is None else norm
        elif node.op_type == "MatMul":
            # Named by the offset that is added to the product
            follower = users[node.output[0]]
            bias = [n for f in follower for n in f.input if known.match(n)]
            assert len(bias) == 1 and bias[0].endswith("bias"), (node.name, bias)
            put(bias[0][:-4] + "weight", value.T)
    return out


def engine_tensors(weights):
    """Names and shapes as stems.cpp's tools/convert_htdemucs.py writes them"""
    for name, a in weights.items():
        parts = name.split(".")
        if name.startswith(("encoder.", "decoder.", "tencoder.", "tdecoder.")):
            if "conv_tr" in parts and parts[-1] == "weight":
                a = a[..., 0] if a.ndim == 4 else a
                ic, oc, k = a.shape
                yield name.replace(".weight", ".weight_mm"), a.transpose(1, 2, 0).reshape(oc * k, ic)
            elif a.ndim >= 3:
                yield name, a.reshape(a.shape[0], a.shape[1], 1, a.shape[2]) if a.ndim == 3 else a
            else:
                yield name, a.reshape(-1, 1, 1)
        elif name == "freq_emb.embedding.weight":
            yield "freq_emb", (a * 10.0 * 0.2).T[:, :, None]
        elif name.startswith("channel_"):
            yield name, a[..., 0] if a.ndim == 3 else a
        elif "in_proj_" in name:
            base, kind = name.rsplit(".in_proj_", 1)
            for part, value in zip("qkv", np.split(a, 3, axis=0)):
                yield f"{base}.{part}_proj.{kind}", value
        else:
            yield name, a


def main(src, dst):
    weights = original_weights(onnx.load(src).graph)
    w = GGUFWriter(dst, "htdemucs")
    w.add_name("htdemucs")
    w.add_string("stems.model", "htdemucs")
    w.add_array("stems.sources", ["drums", "bass", "other", "vocals"])
    w.add_uint32("stems.samplerate", 44100)
    w.add_uint32("stems.audio_channels", 2)
    w.add_uint32("stems.segment_num", 39)
    w.add_uint32("stems.segment_den", 5)
    w.add_uint32("stems.n_models", 1)
    w.add_array("stems.bag_weights", [1.0] * 4)
    w.add_string("stems.license", "MIT (facebookresearch/demucs code and weights)")
    count = size = 0
    for name, value in engine_tensors(weights):
        w.add_tensor("m0." + name, np.ascontiguousarray(value, dtype=np.float32))
        count += 1
        size += value.size
    w.write_header_to_file()
    w.write_kv_data_to_file()
    w.write_tensors_to_file()
    w.close()
    print(f"{len(weights)} weights, {count} tensors, {size / 1e6:.2f} million values -> {dst}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
