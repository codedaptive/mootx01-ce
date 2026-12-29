#!/usr/bin/env python3
# Stays one file over 150 lines: its usage cannot be printed without numpy and the Core AI
# toolchain, so a split could not be proven to leave the CLI identical.
"""Export a pinned BERT-family model as a Core AI `.aimodel` the Neural Engine
can run: the Arctic sentence encoder with a CLS-pooled output (ADR-028 E4), or
the ms-marco pair classifier with a logit output (ADR-029 D2,
`--kind cross-encoder`).

This is the one Apple asset per model (ADR-029). It carries one static
entrypoint per product shape, `r<rows>_l<length>` for the six shapes in `SHAPES`
(1×32, 1×64, 16×128, 64×128, 16×256, 1×512), every entrypoint sharing
one copy of the weights. The seams on macOS 27 and iOS 27 pad a chunk to the
shape that holds it and call that entrypoint. There is no `main` and no
dynamic axis: the Neural Engine compiles a program per exact shape, so a
bounded, fixed set of shapes is what lets the model stay there.

Weights and activations are fp16, the engine's arithmetic. The inputs are in
types the engine accepts: `input_ids` and `token_type_ids` Int16 (both
vocabularies are 30,522 ids; the export fails for a vocabulary above 32,767),
`attention_mask` Float16 (1 on a real token, 0 on pad). The encoder returns
`pooled` `[B, 384]` fp16, pooled inside so a padded row cannot be pooled
wrongly; the cross encoder returns `logits` `[B]` fp16.

fp16 is safe because the wrapper applies a finite mask. HF's own mask adds
`finfo(fp16).min` to the attention scores of pad positions; a score plus that
overflows to -inf and an all-pad row becomes NaN. The wrappers here run the
embeddings and then each encoder layer themselves, adding
`(1 - mask) * -1e4` instead: large enough that pad carries no weight, small
enough to stay finite in fp16. The export checks that every row of a batch
padded with all-pad rows stays finite.

Runs from the Core AI PyTorch environment (coreai-torch and its runtime);
name it with COREAI_PYTHON, as `build-all.sh` does. The model is loaded from a
verified local snapshot only; nothing is fetched.

Outputs, under --output-dir (this script writes ONE asset; a two-asset
embed/encode pair is laid out by `manifest_tools.py pack-two-asset`):
  <artifact-name>.aimodel          the Core AI asset (one entrypoint per shape)
  <artifact-name>.export.json      source digests, entrypoints, the fixture's
                                   float32 reference vectors or logits, and per
                                   entrypoint the saved asset's max abs
                                   difference against the float32 HF model
                                   (Arctic: the minimum cosine, bar 0.9997;
                                   cross encoder: the same top-1 pair)
The export fails (exit 3) when an entrypoint misses its bar or produces a
non-finite value; the manifest is then left untouched.
With --manifest, every `aimodel_dir` entry in the apple manifest (one asset
or a two-asset pair) is replaced by this asset's one entry, digested the way
`fetch-release.sh` verifies it.
"""
from __future__ import annotations

import argparse
import asyncio
import hashlib
import json
import shutil
import sys
import time
from pathlib import Path

import numpy as np
import torch
import transformers
from coreai.runtime import AIModelAssetMetadata
from coreai_torch import TorchConverter, get_decomp_table

sys.path.insert(0, str(Path(__file__).resolve().parent))
import manifest_tools  # noqa: E402  (beside this script)
from coreai_optimize import coreai_optimize  # noqa: E402  (beside this script)

# The product's shapes (rows, length), from SPEC-COREAI-PREPARE Part 5: 1×32
# and 1×64 for queries (99% of queries fit 64 tokens), 64×128 for the span
# drain's chunks (99% of spans fit 128), 16×128 and 16×256 for rerank batches
# (94% of pairs fit 128), 1×512 for anything longer, one input at a time. Every
# shape is a Neural Engine compile at a binary's first load (these six: about
# 80 s for Arctic on first load). The seams
# (`CorpusKitProviders/Encoder/ShapeLadder.swift`) read the shapes back from
# the asset's entrypoint names and plan each chunk onto the smallest shape that
# holds it. The sizes live in one place, SHAPE_LADDER in
# encoder_manifest/constants.py; this tuple reads them from it, in ladder order.
SHAPES = tuple(manifest_tools.shape_size(shape) for shape in manifest_tools.SHAPE_LADDER)
# The longest shape: the sequence the tokenizers truncate to and the profile's
# max_sequence must equal.
MAX_LENGTH = max(length for _, length in SHAPES)
# The pad positions' additive attention bias. finfo(fp16).min (what HF adds)
# overflows to -inf when a score is added to it; -1e4 drives a pad position's
# softmax weight to zero and stays finite in fp16 (largest 65,504).
MASK_NEGATIVE = -1e4
# Int16 holds ids up to 32,767; both pinned vocabularies are 30,522.
INT16_MAX = 32767
# Arctic's agreement bar: the fp16 asset's pooled vectors against float32 on
# the fixture. 0.9997 is set from the engine's own fp16 arithmetic (the asset
# measured 0.99984 on the Neural Engine, 0.9999993 on the GPU) and from the
# search-match test that stands behind it: 100 LongMemEval questions over
# 49,009 stored float32 passages queried with fp16 vectors gave recall@10
# 0.6762 against 0.6762, 98.6% of top-10 lists identical and the same top
# result on 98 of 100.
MIN_COSINE = 0.9997

# The same two sentences the CoreML seam's fixture uses, plus one long
# passage, so the pad path (row two and three padded to the longest) is
# exercised at export time.
FIXTURE_TEXTS = [
    "Represent this sentence for searching relevant passages: what is the capital of france",
    "the api timeout is 30 seconds",
    "grocery list apples and oranges and a long tail of words to make this row the longest "
    "of the three so the other two rows are padded with mask zeros behind their tokens",
]
SOURCE_FILES = ("config.json", "tokenizer.json", "model.safetensors", "vocab.txt")

# The pair fixture: one query against three spans of different lengths, so
# the padded rows of a batch are exercised at export time.
PAIR_QUERY = "what is the capital of france"
PAIR_SPANS = [
    "paris is the capital and largest city of france",
    "the api timeout is 30 seconds",
    "grocery list apples and oranges and a long tail of words to make this row the longest "
    "of the three so the other two rows are padded with mask zeros behind their tokens",
]


def entrypoint_name(rows: int, length: int) -> str:
    """The entrypoint the seams call for a chunk padded to `[rows, length]`."""
    return f"r{rows}_l{length}"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def finite_mask_bias(attention_mask: torch.Tensor) -> torch.Tensor:
    """`[B, L]` mask (1 real, 0 pad) to the `[B, 1, 1, L]` additive score bias."""
    return (1.0 - attention_mask[:, None, None, :]) * MASK_NEGATIVE


def run_layers(encoder: torch.nn.Module, hidden: torch.Tensor, bias: torch.Tensor) -> torch.Tensor:
    """Each encoder layer in turn with the finite bias, never HF's own mask."""
    for layer in encoder.layer:
        out = layer(hidden, attention_mask=bias)
        hidden = out[0] if isinstance(out, tuple) else out
    return hidden


class EnginePooled(torch.nn.Module):
    """Int16 ids and Float16 mask `[B, L]` in; the pooled `[B, dim]` out: the
    CLS token state, or the mask-weighted mean of the token states (the
    MiniLM profile's pooling), where an all-pad row divides by one instead
    of zero, as the Rust mean-pooling path does."""

    def __init__(self, wrapped: torch.nn.Module, pooling: str) -> None:
        super().__init__()
        self.wrapped = wrapped
        self.pooling = pooling

    def forward(self, input_ids: torch.Tensor, attention_mask: torch.Tensor) -> torch.Tensor:
        hidden = self.wrapped.embeddings(input_ids=input_ids.to(dtype=torch.int64))
        states = run_layers(self.wrapped.encoder, hidden, finite_mask_bias(attention_mask))
        if self.pooling == "cls":
            return states[:, 0, :]
        mask = attention_mask.to(dtype=states.dtype).unsqueeze(-1)
        return (states * mask).sum(dim=1) / mask.sum(dim=1).clamp(min=1.0)


class EnginePairLogit(torch.nn.Module):
    """Int16 ids and segment ids and a Float16 mask `[B, L]` in; one logit per
    row out, through the classifier's own pooler and head."""

    def __init__(self, wrapped: torch.nn.Module) -> None:
        super().__init__()
        self.wrapped = wrapped

    def forward(self, input_ids: torch.Tensor, attention_mask: torch.Tensor, token_type_ids: torch.Tensor) -> torch.Tensor:
        bert = self.wrapped.bert
        hidden = bert.embeddings(input_ids=input_ids.to(dtype=torch.int64), token_type_ids=token_type_ids.to(dtype=torch.int64))
        states = run_layers(bert.encoder, hidden, finite_mask_bias(attention_mask))
        return self.wrapped.classifier(bert.pooler(states)).squeeze(-1)


def float32_reference(model: torch.nn.Module, cross: bool, pooling: str, encoded: dict[str, np.ndarray]) -> np.ndarray:
    """The float32 HF model's output for `encoded` (int64 ids, its own mask)."""
    tensors = {name: torch.tensor(value, dtype=torch.int64) for name, value in encoded.items()}
    with torch.inference_mode():
        if cross:
            return model(**tensors, return_dict=False)[0][:, 0].numpy().astype(np.float32)
        states = model(**tensors, return_dict=False)[0]
        if pooling == "cls":
            return states[:, 0, :].numpy().astype(np.float32)
        mask = tensors["attention_mask"].to(dtype=states.dtype).unsqueeze(-1)
        return ((states * mask).sum(dim=1) / mask.sum(dim=1).clamp(min=1.0)).numpy().astype(np.float32)


def engine_feed(encoded: dict[str, np.ndarray], start: int, rows: int) -> dict[str, np.ndarray]:
    """Rows `start..<start+rows` of `encoded` in the asset's input types, the
    rows past the fixture's end all pad and all mask 0."""
    feed = {}
    for name, value in encoded.items():
        block = np.zeros((rows, value.shape[1]), dtype=value.dtype)
        part = value[start:start + rows]
        block[: part.shape[0]] = part
        feed[name] = block.astype(np.float16 if name == "attention_mask" else np.int16)
    return feed


async def check_asset(asset_path: Path, names: list[str], output_name: str, cross: bool, pooling: str,
                      reference_model: torch.nn.Module, tokenize) -> list[dict[str, object]]:
    """Run every entrypoint of the saved asset on the fixture, the fixture
    tokenised to the entrypoint's length and cut into chunks of its rows
    (each chunk padded with all-pad rows), against the float32 HF model on
    the same tokens. One record per entrypoint."""
    import coreai.runtime as runtime
    from coreai.authoring import AIModelAsset

    options = runtime.SpecializationOptions.from_preferred_compute_unit_kind(runtime.ComputeUnitKind.neural_engine())
    checks: list[dict[str, object]] = []
    async with AIModelAsset.load(asset_path).executable(options) as executable:
        for rows, length in SHAPES:
            name = entrypoint_name(rows, length)
            encoded = tokenize(length)
            count = encoded["input_ids"].shape[0]
            want = float32_reference(reference_model, cross, pooling, encoded)
            function = executable.load_function(name)
            got_rows: list[np.ndarray] = []
            finite = True
            for start in range(0, count, rows):
                feed = engine_feed(encoded, start, rows)
                result = await function({key: runtime.NDArray(feed[key]) for key in names})
                out = result[output_name].numpy().astype(np.float32)
                finite = finite and bool(np.all(np.isfinite(out)))
                got_rows.append(out[: min(rows, count - start)])
            got = np.concatenate(got_rows)
            record: dict[str, object] = {
                "entrypoint": name,
                "max_abs_diff": float(np.max(np.abs(got - want))),
                "all_rows_finite": finite,
            }
            if cross:
                record["top1"] = int(np.argmax(got))
                record["top1_float32"] = int(np.argmax(want))
                record["passed"] = finite and record["top1"] == record["top1_float32"]
            else:
                g = got / np.linalg.norm(got, axis=1, keepdims=True)
                w = want / np.linalg.norm(want, axis=1, keepdims=True)
                record["min_cosine"] = float(np.min((g * w).sum(axis=1)))
                record["passed"] = finite and record["min_cosine"] >= MIN_COSINE
            print(f"{name}: {json.dumps({k: v for k, v in record.items() if k != 'entrypoint'})}", flush=True)
            checks.append(record)
    return checks


def parser() -> argparse.ArgumentParser:
    result = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    result.add_argument("--source-dir", required=True, type=Path, help="verified local HF snapshot of the encoder")
    result.add_argument("--output-dir", required=True, type=Path)
    result.add_argument("--kind", choices=("encoder", "cross-encoder"), default="encoder",
                        help="encoder: pooled [B, dim] output (see --pooling); cross-encoder: one logit per pair, [B] output")
    result.add_argument("--artifact-name", default="ArcticEmbedS")
    result.add_argument("--dim", type=int, default=384)
    result.add_argument("--pooling", choices=("cls", "mean"), default="cls",
                        help="encoder only: how the token states become the [B, dim] output; must match the profile's manifest pooling")
    result.add_argument("--max-sequence", type=int, default=512,
                        help="the profile's tokenizer clamp; at most the longest shape (512), which every asset carries")
    result.add_argument("--vocab", type=Path, help="vocab.txt to place beside the asset (the one build-all passes; its sha256 must equal the Apple manifest's tokenizer_hash)")
    result.add_argument("--manifest", type=Path, help="apple manifest whose aimodel_dir entries (one asset or a two-asset pair) are replaced by this asset's one entry")
    result.add_argument("--force", action="store_true", help="replace an existing asset")
    result.add_argument("--include-debug-info", action="store_true")
    return result


def main() -> int:
    args = parser().parse_args()
    source: Path = args.source_dir
    for name in SOURCE_FILES:
        if not (source / name).is_file():
            print(f"missing source file {source / name}", file=sys.stderr)
            return 2
    if args.max_sequence > MAX_LENGTH:
        print(f"--max-sequence {args.max_sequence} is above the longest shape {MAX_LENGTH}", file=sys.stderr)
        return 2

    cross = args.kind == "cross-encoder"
    print(f"Loading {source} (local files only, fp16 export, float32 reference, {args.kind})")
    tokenizer = transformers.AutoTokenizer.from_pretrained(source, local_files_only=True)
    if len(tokenizer) > INT16_MAX:
        print(f"vocabulary of {len(tokenizer)} ids does not fit the Int16 input_ids (at most {INT16_MAX})", file=sys.stderr)
        return 2

    def load() -> torch.nn.Module:
        if cross:
            # The sequence classifier carries its own pooler and the one-label
            # head; the export emits the logit directly, nothing pools outside.
            loaded = transformers.AutoModelForSequenceClassification.from_pretrained(
                source, local_files_only=True, attn_implementation="eager")
        else:
            loaded = transformers.AutoModel.from_pretrained(
                source, local_files_only=True, add_pooling_layer=False, attn_implementation="eager")
        return loaded.eval()

    reference_model = load().to(torch.float32)
    config = reference_model.config
    if int(getattr(config, "max_position_embeddings", 0)) < MAX_LENGTH:
        print(f"max_position_embeddings {config.max_position_embeddings} is below the longest shape {MAX_LENGTH}", file=sys.stderr)
        return 2
    if cross:
        if int(getattr(config, "num_labels", 0)) != 1:
            print("only scalar (num_labels == 1) pair classifiers are supported", file=sys.stderr)
            return 2
        names = ["input_ids", "attention_mask", "token_type_ids"]
        output_name = "logits"
        fixture = {"query": PAIR_QUERY, "spans": PAIR_SPANS}

        def tokenize(length: int) -> dict[str, np.ndarray]:
            encoded = tokenizer([PAIR_QUERY] * len(PAIR_SPANS), PAIR_SPANS, padding="max_length", truncation=True,
                                max_length=min(length, args.max_sequence), return_tensors="np")
            return {name: encoded[name] for name in names}
    else:
        hidden = int(config.hidden_size)
        if hidden != args.dim:
            print(f"model hidden_size {hidden} does not equal --dim {args.dim}", file=sys.stderr)
            return 2
        names = ["input_ids", "attention_mask"]
        output_name = "pooled"
        fixture = {"texts": FIXTURE_TEXTS}

        def tokenize(length: int) -> dict[str, np.ndarray]:
            encoded = tokenizer(FIXTURE_TEXTS, padding="max_length", truncation=True,
                                max_length=min(length, args.max_sequence), return_tensors="np")
            return {name: encoded[name] for name in names}

    # The profile's pooling is baked into the asset: the adapter reads
    # `pooled` as-is, so an asset pooled the wrong way would feed
    # incompatible vectors to recall.
    model = load().half()
    wrapper = (EnginePairLogit(model) if cross else EnginePooled(model, args.pooling)).eval()

    mode = TorchConverter.Mode.DEBUG if args.include_debug_info else TorchConverter.Mode.RELEASE
    converter = TorchConverter(mode=mode)
    started = time.monotonic()
    entrypoints = []
    for rows, length in SHAPES:
        # Fixed example inputs of this shape; no Dim, so the
        # entrypoint is static.
        example = {name: (torch.ones((rows, length), dtype=torch.float16) if name == "attention_mask"
                          else torch.zeros((rows, length), dtype=torch.int16) if name == "token_type_ids"
                          else torch.ones((rows, length), dtype=torch.int16)) for name in names}
        exported = torch.export.export(wrapper, args=(), kwargs=example).run_decompositions(get_decomp_table())
        name = entrypoint_name(rows, length)
        converter = converter.add_exported_program(
            exported_program=exported, input_names=names, output_names=[output_name], entrypoint_name=name)
        entrypoints.append(name)
        print(f"exported {name} ({time.monotonic() - started:.0f}s)", flush=True)
    program = converter.to_coreai()
    coreai_core = coreai_optimize(program)

    output_dir: Path = args.output_dir
    output_dir.mkdir(parents=True, exist_ok=True)
    asset_path = output_dir / f"{args.artifact_name}.aimodel"
    if asset_path.exists():
        if not args.force:
            print(f"{asset_path} exists; pass --force to replace it", file=sys.stderr)
            return 2
        shutil.rmtree(asset_path) if asset_path.is_dir() else asset_path.unlink()
    metadata = AIModelAssetMetadata()
    shapes_text = f"fp16, {len(entrypoints)} static entrypoints r<rows>_l<length>"
    if cross:
        metadata.author = "sentence-transformers"
        metadata.license = "Apache-2.0"
        metadata.model_description = (
            f"cross-encoder/ms-marco-MiniLM-L-6-v2 pair classifier, one logit per pair, {shapes_text}. "
            "Source: https://huggingface.co/cross-encoder/ms-marco-MiniLM-L-6-v2"
        )
    else:
        metadata.author = "Snowflake"
        metadata.license = "Apache-2.0"
        metadata.model_description = (
            f"{args.artifact_name} sentence encoder, {args.pooling} pooled, {shapes_text}. "
            "Source: https://huggingface.co/Snowflake/snowflake-arctic-embed-s"
        )
    metadata.creation_date = int(time.time())
    program.save_asset(asset_path, metadata)
    print(f"saved {asset_path} ({time.monotonic() - started:.0f}s)", flush=True)
    if args.vocab is not None:
        shutil.copyfile(args.vocab, output_dir / "vocab.txt")
        print(f"placed vocab.txt beside the asset from {args.vocab}")

    checks = asyncio.run(check_asset(asset_path, names, output_name, cross, args.pooling, reference_model, tokenize))
    full = tokenize(MAX_LENGTH)
    passed = all(check["passed"] for check in checks)
    record = {
        "artifact": asset_path.name,
        "asset_sha256": manifest_tools.artifact_digest(asset_path, "aimodel_dir" if asset_path.is_dir() else None),
        "asset_size_bytes": sum(p.stat().st_size for p in asset_path.rglob("*") if p.is_file()) if asset_path.is_dir() else asset_path.stat().st_size,
        "dtype": "float16",
        "kind": args.kind,
        "entrypoints": entrypoints,
        "inputs": {name: "float16" if name == "attention_mask" else "int16" for name in names},
        "output": {"logits": ["rows", "float16"]} if cross else {"pooled": ["rows", args.dim, "float16"], "pooling": args.pooling},
        "mask_negative": MASK_NEGATIVE,
        "source_dir": str(source),
        "source_files": {name: sha256(source / name) for name in SOURCE_FILES},
        "fixture": fixture,
        "fixture_token_counts": full["attention_mask"].sum(axis=1).tolist(),
        "reference_vectors": float32_reference(reference_model, cross, args.pooling, full).tolist(),
        "checks": checks,
        "max_abs_diff": max(float(check["max_abs_diff"]) for check in checks),
        "passed": passed,
        "coreai_torch": getattr(sys.modules["coreai_torch"], "__version__", "?"),
        "coreai_core": coreai_core,
        "torch": torch.__version__,
        "transformers": transformers.__version__,
    }
    if not cross:
        record["min_cosine"] = min(float(check["min_cosine"]) for check in checks)
        record["min_cosine_bar"] = MIN_COSINE
    (output_dir / f"{args.artifact_name}.export.json").write_text(json.dumps(record, indent=2) + "\n")
    print(f"wrote {output_dir / (args.artifact_name + '.export.json')}")
    if not passed:
        failed = [check["entrypoint"] for check in checks if not check["passed"]]
        print(f"entrypoints below their bar against float32: {failed}; the manifest is not updated", file=sys.stderr)
        return 3

    if args.manifest is not None:
        # Drops every aimodel_dir entry, so a recorded two-asset pair gives way to this one asset.
        manifest = manifest_tools.load_manifest(args.manifest)
        entry = {"path": asset_path.name, "sha256": record["asset_sha256"], "type": "aimodel_dir"}
        files = [f for f in manifest.get("files", []) if f.get("type") != "aimodel_dir"]
        files.append(entry)
        manifest["files"] = files
        manifest.setdefault("ext", {})["coreai_export"] = {
            "dtype": "float16", "shapes": entrypoints,
            "output": output_name, "coreai_torch": record["coreai_torch"],
            "coreai_core": record["coreai_core"],
        }
        if not cross:
            manifest["ext"]["coreai_export"]["pooling"] = args.pooling
        manifest_tools.validate_coverage(manifest, "apple")
        manifest_tools.write_manifest(args.manifest, manifest)
        print(f"recorded {asset_path.name} in {args.manifest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
