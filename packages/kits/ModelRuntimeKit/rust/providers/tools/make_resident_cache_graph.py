import argparse
import json
from pathlib import Path

import numpy as np
from onnx import TensorProto, helper


_BRANCHES = [(layer, proj) for layer in range(2) for proj in ("q_proj", "v_proj")]
_ADAPTERS = [
    {
        "name": f"layers.{layer}.{projection}.{role.lower()}",
        "layer": layer,
        "projection": projection,
        "role": role,
        "shape": shape,
        "dtype": "float16",
    }
    for layer, projection in _BRANCHES
    for role, shape in (("A", [2, 4]), ("B", [4, 2]))
]
_F16 = TensorProto.FLOAT16
_CACHE = [2, 1, 2, 8, 4]


def _projection(nodes, branch, adapted):
    weight = branch + ".weight"
    base = branch + "_base" if adapted else branch
    nodes.extend([
        helper.make_node("Transpose", [weight], [weight + "_T"]),
        helper.make_node("MatMul", ["h", weight + "_T"], [base]),
    ])
    if adapted:
        nodes.extend([
            helper.make_node("Transpose", [branch + ".a"], [branch + "_At"]),
            helper.make_node("Transpose", [branch + ".b"], [branch + "_Bt"]),
            helper.make_node("MatMul", ["h", branch + "_At"], [branch + "_low"]),
            helper.make_node("MatMul", [branch + "_low", branch + "_Bt"], [branch + "_delta"]),
            helper.make_node("Add", [base, branch + "_delta"], [branch]),
        ])


def _model(weights, decode, adapted):
    inputs = [
        helper.make_tensor_value_info("input_ids", TensorProto.INT32, [1, 1 if decode else 4]),
        helper.make_tensor_value_info("attention_mask", TensorProto.INT32, [1, 8 if decode else 4]),
        helper.make_tensor_value_info("cache_pos" if decode else "position", TensorProto.INT32, [1]),
    ]
    outputs = [helper.make_tensor_value_info("logits", TensorProto.FLOAT, [1, 8])]
    initializers = list(weights)
    nodes = [helper.make_node("Gather", ["E", "input_ids"], ["h"], axis=0)]
    branches = [f"layers.{layer}.{proj}" for layer, proj in _BRANCHES]
    for branch in branches:
        _projection(nodes, branch, adapted)
    nodes.extend([
        helper.make_node("Sum", branches, ["combined"]),
        helper.make_node("ReduceMean", ["combined"], ["mean"], axes=[1], keepdims=0),
        helper.make_node("Transpose", ["Wo"], ["Wo_T"]),
        helper.make_node("MatMul", ["mean", "Wo_T"], ["scores"]),
        helper.make_node("Cast", ["scores"], ["logits"], to=TensorProto.FLOAT),
    ])
    for name, increment in (("cache_k", 1), ("cache_v", 2)):
        inputs.append(helper.make_tensor_value_info(name, _F16, _CACHE))
        outputs.append(helper.make_tensor_value_info("present_" + name, _F16, _CACHE))
        initializers.append(helper.make_tensor(name + "_step", _F16, [], [increment]))
        nodes.append(helper.make_node("Add", [name, name + "_step"], ["present_" + name]))
    if adapted:
        initializers.append(helper.make_tensor("flat_shape", TensorProto.INT64, [1], [-1]))
        flattened = []
        for spec in _ADAPTERS:
            name = spec["name"]
            inputs.append(helper.make_tensor_value_info(name, _F16, spec["shape"]))
            flattened.append(name + "_flat")
            nodes.append(helper.make_node("Reshape", [name, "flat_shape"], [flattened[-1]]))
        nodes.append(helper.make_node("Concat", flattened, ["lora_echo"], axis=0))
        outputs.append(helper.make_tensor_value_info("lora_echo", _F16, [64]))
    return helper.make_model(
        helper.make_graph(nodes, "resident_cache", inputs, outputs, initializers),
        producer_name="make_resident_cache_graph", ir_version=8,
        opset_imports=[helper.make_opsetid("", 17)],
    )


def make_resident_cache_graph(directory: Path):
    rng = np.random.default_rng(17)
    weights = []
    projections = [(f"layers.{layer}.{proj}.weight", 4) for layer, proj in _BRANCHES]
    for name, rows in [("E", 8), *projections, ("Wo", 8)]:
        values = rng.integers(-8, 9, size=(rows, 4)) / 16
        weights.append(helper.make_tensor(name, _F16, values.shape, values.flatten()))
    for variant in ("base", "plain"):
        folder = directory / variant
        folder.mkdir(parents=True, exist_ok=True)
        for phase in ("prefill", "decode"):
            model = _model(weights, decode=phase == "decode", adapted=variant == "base")
            (folder / f"{phase}.onnx").write_bytes(model.SerializeToString(deterministic=True))
    manifest = {"checkpoint_sha256": "1" * 64, "adapter_inputs": _ADAPTERS}
    (directory / "base/base-manifest.json").write_bytes(json.dumps(manifest, separators=(",", ":")).encode())


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path)
    make_resident_cache_graph(parser.parse_args().directory)
