# Sourced by build-all.sh: its usage text and the missing-value check of its option parser.

usage() {
  cat <<'EOF'
Usage: build-all.sh --output-root ABSOLUTE_DIR [OPTIONS]

Profiles:
  --profile arctic   Snowflake/snowflake-arctic-embed-s, CLS, query prefix,
                     max sequence 512 (default; encoder-models-arctic-v2-apple.json;
                     Apple only; needs --two-asset-export and --two-asset-record)
  --profile minilm   sentence-transformers/all-MiniLM-L6-v2, mean, max 256
                     (Apple and ONNX manifests; needs --onnx-source)
  --profile minilm-cross
                     cross-encoder/ms-marco-MiniLM-L-6-v2, the retrieval-time
                     pair classifier (one logit per query/span pair), pair
                     limit 512 (cross-encoder-models-apple.json; Apple only;
                     needs --two-asset-export and --two-asset-record)

Input:
  --source-dir DIR   Use a local pinned HF snapshot for the Core AI export.
                     This is the release-safe default mode.
  --allow-network    Permit downloads/HF resolution; refused with --source-dir.
                     The Core AI leg needs one of the two; --onnx-only needs
                     neither.
  --onnx-source DIR  The pinned lab artifact directory holding the ONNX graph
                     and weights the ONNX manifest names (ext.onnx_source).
                     Required by the minilm profile; refused by the others.
                     The import runs under ONNX_PYTHON, a python with the
                     onnx package installed.
  --onnx-only        Build only the ONNX package, no Core AI leg; minilm
                     profile only.
  --two-asset-export PREFIX
                     Lay out the aimodel two-asset export as the Apple artifact
                     instead of running the Core AI export. Each half is
                     PREFIX-embed.aimodel (flat layout) when present, else
                     PREFIX-embed/model.aimodel (export layout); likewise for
                     encode. The pack checks each half's function names
                     (embed_<shape> / encode_<shape>, the six shapes) and
                     their tensor signatures through Core AI. It also refuses a
                     pack target that overlaps a source, which reads no asset. The pack runs under COREAI_PYTHON (the Core AI
                     PyTorch environment's python) when set, else under
                     PYTHON_BIN; it names COREAI_PYTHON, and lays out
                     nothing, only where that python lacks Core AI.
  --two-asset-record FILE
                     The pair's accuracy record (export-coreai's .export.json
                     shape, chained embed->encode against float32). Required
                     with --two-asset-export: without it, or when it misses
                     the cross-encoder bar or is not for these halves, the pack exits 3 and lays out nothing.

Outputs:
  OUTPUT_ROOT/apple  <artifact>.aimodel and its export record, or with
                     --two-asset-export <artifact>-embed.aimodel and
                     <artifact>-encode.aimodel; plus vocab.txt (Core AI, ADR-029)
  OUTPUT_ROOT/onnx   vocab.txt and <artifact>/ (the graph with its weights
                     file), verified against the ONNX manifest; written only
                     by the minilm profile
  OUTPUT_ROOT/<model_id>-onnx.tar.gz
                     the ONNX package as the release tarball (pack-onnx)

Overrides:
  --model-id ID --hf-repo OWNER/NAME --revision FULL_40_HEX
  --artifact-name NAME --dim N --pooling mean|cls
  --query-prefix TEXT --doc-prefix TEXT --max-sequence N
  --window-words N --overlap-divisor N --max-spans N
  --apple-manifest FILE

Other:
  --force                  Replace exact Apple output artifacts.
EOF
}

need_value() {
  if [ "$#" -lt 2 ]; then
    echo "missing value for $1" >&2
    usage >&2
    exit 2
  fi
}
