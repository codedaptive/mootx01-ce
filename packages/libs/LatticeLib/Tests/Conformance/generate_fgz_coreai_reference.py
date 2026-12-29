import argparse
import hashlib
import json
from pathlib import Path

import numpy as np


parser = argparse.ArgumentParser()
parser.add_argument("asset_dir", type=Path)
parser.add_argument("prompt_vector", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()

names = ["inputs-main.npz", "engine_outputs-main.npz", "engine_outputs-gpu-main.npz"]
paths = [args.asset_dir / name for name in names] + [args.prompt_vector]
sources = [{"name": path.name, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()} for path in paths]
prompts = json.loads(args.prompt_vector.read_text())["cases"]
counts = [14, 2, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]
cases = []
with np.load(paths[0], allow_pickle=False) as inputs, np.load(paths[1], allow_pickle=False) as ne, np.load(paths[2], allow_pickle=False) as gpu:
    for i, labels in enumerate(counts):
        prompt = prompts[i]
        ids = prompt["ids"]
        if i == 0:
            markers = [index for index, value in enumerate(ids) if value == 50368]
            ids = ids[:markers[14]] + ids[ids.index(50369):]
        mask = inputs["attention_mask"][i, 0].astype(bool)
        actual = (inputs["input_hi"][i, 0].astype(np.int32) * 256 + inputs["input_lo"][i, 0].astype(np.int32))[mask]
        assert actual.tolist() == ids, f"input ids differ for case {i}: {prompt['name']}"
        cases.append({"name": prompt["name"], "labels": labels, "trimmed": i == 0,
                      "logits": {"neural_engine": ne[str(i)][:labels].astype(float).tolist(),
                                 "gpu": gpu[str(i)][:labels].astype(float).tolist()}})

reference = {
    "schema": "gliclass_fgz_coreai_reference_v1",
    "generator": {"path": "packages/libs/LatticeLib/Tests/Conformance/generate_fgz_coreai_reference.py", "numpy": np.__version__},
    "asset_sha256": "009a6367db3c486d21b216619412fc2132f16b1c95419e76342207822c24bbef",
    "sources": sources,
    "cases": cases,
}
args.output.write_text(json.dumps(reference, indent=2) + "\n")
print(f"Wrote {len(cases)} cases to {args.output}")
