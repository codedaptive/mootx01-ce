#!/usr/bin/env python3
# Stays one file over 150 lines: its usage cannot be printed without numpy and torch, so a
# split could not be proven to leave the CLI identical.
"""Export a pinned BERT-family model as the ONNX Runtime asset the Rust build loads: the Arctic span encoder
(`pooled`, CLS state), the ms-marco MiniLM cross encoder (`logits`, `--kind cross-encoder`) or an LLMLingua-2 token
classifier (`keep_logit`, `--kind token-classifier`: one 1 x 512 shape, the keep logit minus the drop logit, as the
Core AI LLMLingua package returns; fp16 probabilities near 1.0 would tie tokens the compressor ranks).

The parameters match the Core AI export (`export-coreai.py`), because on Apple hardware ONNX Runtime runs this asset
through its Core ML provider and the two ports must produce the same vectors and scores:

- fp16 weights and activations;
- the attention mask applied as a finite large negative (-1e4) by layers the wrapper runs itself (fp16 tops out at
  65,504: the usual finfo.min mask overflows and an all-padding row turns into NaN);
- one fixed-shape graph per padded size of the shared ladder (`--shapes`, rows x length), so no runtime ever compiles a
  program per input length. A single flexible-shape graph splits into many Core ML partitions and runs mostly on the
  CPU, so the shapes are fixed here as they are in Core AI;
- outputs `pooled` [rows, dim] (encoder), `logits` [rows] (cross encoder) or `keep_logit` [1, 512] (token
  classifier), fp16.

The encoder and cross encoder take int32 `input_ids` (and the cross encoder's `token_type_ids`), because ONNX's lookup
takes int32 or int64 indices; Core AI's are Int16. `attention_mask` is float16 in both. The token classifier takes each
id as three Float16 digits `input_high`, `input_mid` and `input_low` (ModelRuntimeKit's token-id split base64,
id = (high * 64 + mid) * 64 + low) plus a Float16 `attention_mask`, since the Neural Engine refuses int32 inputs; the
graph rebuilds the id.

The token-classifier export is a user export tool that must produce the token-classifier-hilo form exactly: the same
input names, Float16 inputs and weights, and the output `keep_logit`.

Every graph references ONE external weights file (`<artifact>.weights`): the weight tensors are byte-identical across
shapes, so the asset costs one copy of the weights on disk plus a few hundred kilobytes per shape.

Checks, written to `<artifact>.export.json`, run on the CPU provider against the float32 Hugging Face model on the
fixture texts at every shape: encoder minimum cosine >= 0.9997 (the bar the Core AI export uses), cross encoder the
same order and max |logit| difference <= 0.1, token classifier keep decisions (at probability 0.5) agreeing on at
least 99.5% of tokens. The export fails if a bar is missed. Placement (the Neural Engine
through the Core ML provider) is a separate measurement on Apple hardware.

Outputs, under --output-dir:
  <artifact>/<artifact>-r<rows>_l<len>.onnx   one graph per shape
  <artifact>/<artifact>.weights               the shared weights
  <artifact>.export.json                       source digests, shapes, digests, check results

Runs from an environment with torch, transformers, onnx and onnxruntime. The model is read from a verified local
snapshot only; nothing is fetched.

  export-onnx.py --source-dir SNAPSHOT --output-dir OUT [--kind encoder|cross-encoder|token-classifier]
                 [--artifact-name NAME]
                 [--shapes 1x32,1x64,...] [--force]
"""
from __future__ import annotations

import argparse
import json
import shutil
import sys
from pathlib import Path

import numpy as np
import torch
import transformers

sys.path.insert(0, str(Path(__file__).resolve().parent))
import manifest_tools  # noqa: E402  (beside this script)
from token_id_split import TokenIdSplit  # noqa: E402  (beside this script)
from input_dtype import input_dtype  # noqa: E402  (beside this script)

# The six-shape ladder shared with the Core AI export (SHAPE_LADDER in encoder_manifest/constants.py), as (rows,
# length). Sorted, because that is the order the shipped -onnx.json manifests record and the order share_weights
# meets each tensor first, so the shared weights blob and its digest stay the same.
# Which shape a batch runs at (the pick rule and how sorted inputs are cut into chunks) lives in the seams
# (`ShapeLadder` in `ShapeLadder.swift`), not here.
DEFAULT_SHAPES = sorted(manifest_tools.shape_size(shape) for shape in manifest_tools.SHAPE_LADDER)
MASK_NEGATIVE = -1e4
FIXTURE_TEXTS = [
    "Represent this sentence for searching relevant passages: what is the capital of france",
    "the api timeout is 30 seconds",
    "grocery list apples and oranges and a long tail of words to make this row the longest "
    "of the three so the other two rows are padded with mask zeros behind their tokens",
]
SOURCE_FILES = ("config.json", "tokenizer.json", "model.safetensors", "vocab.txt")
MIN_COSINE = 0.9997
MAX_LOGIT_DIFF = 0.1
# The token classifier's id form; the encoder and cross encoder take whole int32 ids.
SPLIT = TokenIdSplit.BASE64


def run_layers(encoder, hidden, extended_mask):
    for layer in encoder.layer:
        out = layer(hidden, attention_mask=extended_mask)
        hidden = out[0] if isinstance(out, tuple) else out
    return hidden


class EncoderPooled(torch.nn.Module):
    """CLS-pooled encoder output with the finite mask."""

    def __init__(self, model):
        super().__init__()
        self.model = model

    def forward(self, input_ids, attention_mask):
        extended = (1.0 - attention_mask[:, None, None, :]) * MASK_NEGATIVE
        hidden = self.model.embeddings(input_ids=input_ids.to(torch.int64))
        return run_layers(self.model.encoder, hidden, extended)[:, 0, :]


class TokenKeepLogit(torch.nn.Module):
    """LLMLingua-2: per-token keep logit minus drop logit, with the finite mask (BERT or XLM-R body)."""

    def __init__(self, model):
        super().__init__()
        self.body = model.roberta if model.config.model_type == "xlm-roberta" else model.bert
        self.classifier = model.classifier

    def forward(self, input_high, input_mid, input_low, attention_mask):
        extended = (1.0 - attention_mask[:, None, None, :]) * MASK_NEGATIVE
        ids = SPLIT.join([p.to(torch.int64) for p in (input_high, input_mid, input_low)])
        hidden = self.body.embeddings(input_ids=ids, token_type_ids=torch.zeros_like(ids))
        logits = self.classifier(run_layers(self.body.encoder, hidden, extended))
        return logits[..., 1] - logits[..., 0]


class CrossEncoderLogit(torch.nn.Module):
    """One relevance logit per (query, passage) pair, with the finite mask."""

    def __init__(self, model):
        super().__init__()
        self.model = model

    def forward(self, input_ids, attention_mask, token_type_ids):
        extended = (1.0 - attention_mask[:, None, None, :]) * MASK_NEGATIVE
        bert = self.model.bert
        hidden = bert.embeddings(input_ids=input_ids.to(torch.int64), token_type_ids=token_type_ids.to(torch.int64))
        hidden = run_layers(bert.encoder, hidden, extended)
        return self.model.classifier(bert.pooler(hidden)).squeeze(-1)


def parse_shapes(text: str | None) -> list[tuple[int, int]]:
    if not text:
        return DEFAULT_SHAPES
    shapes = [tuple(int(v) for v in item.split("x")) for item in text.split(",")]
    if any(r < 1 or length < 1 or length > 512 for r, length in shapes):
        raise SystemExit("every shape must be ROWSxLENGTH with length <= 512")
    return shapes


def share_weights(onnx_path: Path, table: dict, blob: bytearray, weights_name: str) -> None:
    """Point every large initializer of one graph at the shared weights file, appending tensors seen first here."""
    import onnx
    from onnx import numpy_helper
    model = onnx.load(str(onnx_path))
    for init in model.graph.initializer:
        raw = numpy_helper.to_array(init).tobytes()
        if len(raw) < 1024:
            continue                                   # shape-specific constants stay inside the graph
        if init.name not in table:
            blob.extend(b"\0" * ((-len(blob)) % 64))   # 64-byte alignment for memory mapping
            table[init.name] = (len(blob), len(raw))
            blob.extend(raw)
        offset, length = table[init.name]
        if bytes(blob[offset:offset + length]) != raw:
            raise SystemExit(f"{init.name}: differs between shapes, cannot share one weights file")
        dims, dtype, name = list(init.dims), init.data_type, init.name
        init.Clear()
        init.name, init.data_type = name, dtype
        init.dims.extend(dims)
        init.data_location = onnx.TensorProto.EXTERNAL
        for key, value in (("location", weights_name), ("offset", str(offset)), ("length", str(length))):
            entry = init.external_data.add()
            entry.key, entry.value = key, value
    onnx.save(model, str(onnx_path))


def fixture_batch(tokenizer, kind: str, rows: int, length: int):
    texts = (FIXTURE_TEXTS * rows)[:rows]
    if kind == "token-classifier":
        enc = tokenizer(" ".join(FIXTURE_TEXTS * 8), padding="max_length", truncation=True, max_length=length, return_tensors="np")
        ids = enc["input_ids"]
        planes = SPLIT.digits(ids.reshape(-1).tolist())
        feed = {name: np.array(plane, np.float16).reshape(ids.shape) for name, plane in zip(SPLIT.input_names, planes)}
        return enc, {**feed, "attention_mask": enc["attention_mask"].astype(np.float16)}
    if kind == "encoder":
        enc = tokenizer(texts, padding="max_length", truncation=True, max_length=length, return_tensors="np")
        return enc, {"input_ids": enc["input_ids"].astype(np.int32), "attention_mask": enc["attention_mask"].astype(np.float16)}
    passages = (list(reversed(FIXTURE_TEXTS)) * rows)[:rows]
    enc = tokenizer(texts, passages, padding="max_length", truncation=True, max_length=length, return_tensors="np")
    return enc, {"input_ids": enc["input_ids"].astype(np.int32), "attention_mask": enc["attention_mask"].astype(np.float16),
                 "token_type_ids": enc["token_type_ids"].astype(np.int32)}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--source-dir", required=True, type=Path)
    ap.add_argument("--output-dir", required=True, type=Path)
    ap.add_argument("--kind", choices=("encoder", "cross-encoder", "token-classifier"), default="encoder")
    ap.add_argument("--artifact-name", default="ArcticEmbedS")
    ap.add_argument("--shapes", help="comma list ROWSxLENGTH (default: the six-shape ladder shared with Core AI)")
    ap.add_argument("--force", action="store_true", help="replace an existing asset")
    a = ap.parse_args()
    import onnxruntime as ort

    shapes = [(1, 512)] if a.kind == "token-classifier" else parse_shapes(a.shapes)
    out_dir = a.output_dir / a.artifact_name
    if out_dir.exists():
        if not a.force:
            raise SystemExit(f"{out_dir} exists (pass --force to replace)")
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True)
    weights_name = f"{a.artifact_name}.weights"
    load = dict(local_files_only=True, attn_implementation="eager")
    tokenizer = transformers.AutoTokenizer.from_pretrained(a.source_dir, local_files_only=True)
    if a.kind == "encoder":
        reference = transformers.AutoModel.from_pretrained(a.source_dir, add_pooling_layer=False, **load).eval()
        half = transformers.AutoModel.from_pretrained(a.source_dir, add_pooling_layer=False, **load).eval().half()
        wrapper, names, output = EncoderPooled(half).eval(), ["input_ids", "attention_mask"], "pooled"
    elif a.kind == "token-classifier":
        reference = transformers.AutoModelForTokenClassification.from_pretrained(a.source_dir, **load).eval()
        half = transformers.AutoModelForTokenClassification.from_pretrained(a.source_dir, **load).eval().half()
        wrapper, names, output = TokenKeepLogit(half).eval(), [*SPLIT.input_names, "attention_mask"], "keep_logit"
    else:
        reference = transformers.AutoModelForSequenceClassification.from_pretrained(a.source_dir, **load).eval()
        half = transformers.AutoModelForSequenceClassification.from_pretrained(a.source_dir, **load).eval().half()
        wrapper, names, output = CrossEncoderLogit(half).eval(), ["input_ids", "attention_mask", "token_type_ids"], "logits"

    table, blob, checks = {}, bytearray(), []
    for rows, length in shapes:
        path = out_dir / f"{a.artifact_name}-r{rows}_l{length}.onnx"
        example = tuple(torch.ones((rows, length), dtype=getattr(torch, input_dtype(a.kind, n))) for n in names)
        torch.onnx.export(wrapper, example, str(path), input_names=names, output_names=[output], opset_version=18, dynamo=False)
        share_weights(path, table, blob, weights_name)
        print(f"exported r{rows}_l{length}", flush=True)
    (out_dir / weights_name).write_bytes(bytes(blob))

    for rows, length in shapes:
        path = out_dir / f"{a.artifact_name}-r{rows}_l{length}.onnx"
        session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
        enc, feed = fixture_batch(tokenizer, a.kind, rows, length)
        got = session.run(None, feed)[0].astype(np.float64)
        if not np.isfinite(got).all():
            raise SystemExit(f"r{rows}_l{length}: non-finite output")
        with torch.inference_mode():
            if a.kind == "encoder":
                want = reference(input_ids=torch.tensor(enc["input_ids"]),
                                 attention_mask=torch.tensor(enc["attention_mask"]))[0][:, 0, :].double().numpy()
                cos = (got * want).sum(1) / np.linalg.norm(got, axis=1) / np.linalg.norm(want, axis=1)
                check = {"shape": f"r{rows}_l{length}", "min_cosine": round(float(cos.min()), 6),
                         "passed": bool(cos.min() >= MIN_COSINE)}
            elif a.kind == "token-classifier":
                z = reference(input_ids=torch.tensor(enc["input_ids"]), attention_mask=torch.tensor(enc["attention_mask"])).logits[0]
                n = int(enc["attention_mask"].sum())
                want = (z[:, 1] - z[:, 0]).double().numpy()[:n]
                g = got.reshape(-1)[:n]
                agree = float(np.mean((g >= 0) == (want >= 0)))
                check = {"shape": f"r{rows}_l{length}", "keep_agreement": round(agree, 5),
                         "max_abs_logit_diff": round(float(np.abs(g - want).max()), 4), "passed": agree >= 0.995}
            else:
                want = reference(input_ids=torch.tensor(enc["input_ids"]), attention_mask=torch.tensor(enc["attention_mask"]),
                                 token_type_ids=torch.tensor(enc["token_type_ids"])).logits.squeeze(-1).double().numpy()
                diff = float(np.abs(got - want).max())
                same = bool((np.argsort(-got) == np.argsort(-want)).all()) if rows > 1 else True
                check = {"shape": f"r{rows}_l{length}", "max_abs_logit_diff": round(diff, 5), "same_order": same,
                         "passed": diff <= MAX_LOGIT_DIFF and same}
        checks.append(check)
        print(json.dumps(check), flush=True)

    record = {
        "artifact": a.artifact_name, "kind": a.kind, "dtype": "float16", "mask_negative": MASK_NEGATIVE,
        "inputs": {n: input_dtype(a.kind, n) for n in names}, "output": output,
        "shapes": [f"r{r}_l{length}" for r, length in shapes], "weights_file": weights_name,
        "weights_bytes": len(blob), "shared_tensors": len(table),
        "asset_sha256": manifest_tools.directory_sha256(out_dir),
        "source_dir": str(a.source_dir),
        "source_files": {n: manifest_tools.sha256_file(a.source_dir / n) for n in SOURCE_FILES if (a.source_dir / n).exists()},
        "checks": checks, "passed": all(c["passed"] for c in checks),
        "torch": torch.__version__, "transformers": transformers.__version__, "onnxruntime": ort.__version__,
    }
    (a.output_dir / f"{a.artifact_name}.export.json").write_text(json.dumps(record, indent=2) + "\n")
    if not record["passed"]:
        raise SystemExit("export checks failed: see the .export.json")
    print(json.dumps({"asset": str(out_dir), "weights_mb": round(len(blob) / 2**20, 1), "shapes": len(shapes)}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
