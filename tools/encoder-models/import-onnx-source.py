#!/usr/bin/env python3
"""Import a pinned ONNX source artifact as the onnx_dir asset its manifest names.

Why this exists: the MiniLM span-encoder graph is the lab's three-plane pooled
form (input_high, input_mid, input_low and attention_mask in, pooled out).
export-onnx.py cannot make that graph, so the lab artifact is imported as a
pinned source instead: its graph and weights are checked against
ext.onnx_source's sha256, the weights are copied byte for byte, and only the
graph's external-data locations are rewritten, through the onnx API, to the
shipped weights file name. Nothing else in the graph changes.

Runs under a python that has onnx (build-all.sh's ONNX_PYTHON):

  import-onnx-source.py --manifest M --source-dir S --vocab V --output-dir O

writes O/vocab.txt, O/<artifact>/<weights_file> and
O/<artifact>/<artifact>-<shape>.onnx, where <artifact> is the manifest's one
onnx_dir entry, <shape> the one entry of ext.onnx_export.shapes and
<weights_file> ext.onnx_export.weights_file. The rewritten graph is
serialized in memory and its sha256 must equal
ext.onnx_export.graph_sha256[<artifact>-<shape>.onnx], which pins the whole
import (source, rewrite and onnx's serializer) to one graph. Every check,
that one included, runs before anything is written, and the graph file holds
exactly the checked bytes. Exits 1 with "manifest error: ..." on a refusal.
"""

from __future__ import annotations

import argparse
import shutil
import sys
from pathlib import Path

import onnx

sys.path.insert(0, str(Path(__file__).resolve().parent))
import manifest_tools  # noqa: E402  (beside this script)
from manifest_tools import ManifestError  # noqa: E402


def _import(args: argparse.Namespace) -> tuple[Path, str]:
    manifest = manifest_tools.load_manifest(args.manifest)
    graph_source, weights_source = manifest_tools.verify_onnx_source(manifest, args.source_dir)
    artifact, shape, weights_file, external = manifest_tools.onnx_export_plan(manifest)
    target = args.output_dir / artifact
    if target.exists() or target.is_symlink():
        raise ManifestError(f"{target} already exists")
    manifest_tools.check_tokenizer_hash(
        manifest.get("tokenizer_hash"), manifest_tools.sha256_file(args.vocab), str(args.vocab)
    )
    model = onnx.load(str(graph_source), load_external_data=False)
    counts = manifest_tools.rewrite_external_locations(model.graph, weights_file)
    if counts != {weights_source.name: external}:
        raise ManifestError(
            f"external tensors must all point at {weights_source.name} ({external}), got {counts}"
        )
    graph = target / f"{artifact}-{shape}.onnx"
    data = model.SerializeToString()
    digest = manifest_tools.verify_imported_graph(manifest, graph.name, data)
    target.mkdir(parents=True)
    shutil.copyfile(args.vocab, args.output_dir / "vocab.txt")
    shutil.copyfile(weights_source, target / weights_file)
    graph.write_bytes(data)
    return graph, digest


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--source-dir", required=True, type=Path)
    parser.add_argument("--vocab", required=True, type=Path)
    parser.add_argument("--output-dir", required=True, type=Path)
    args = parser.parse_args()
    try:
        graph, digest = _import(args)
    except ManifestError as error:
        print(f"manifest error: {error}", file=sys.stderr)
        return 1
    print(f"imported {graph} sha256 {digest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
