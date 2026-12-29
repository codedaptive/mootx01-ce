#!/usr/bin/env bash
# Build pinned encoder artifacts outside git, with exact cross-platform identity.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PYTHON_BIN="${PYTHON_BIN:-python3}"

PROFILE="arctic"
KIND="encoder"
OUTPUT_ROOT=""
SOURCE_DIR=""
ALLOW_NETWORK=0
ONNX_SOURCE=""
ONNX_ONLY=0
FORCE=0
TWO_ASSET_EXPORT=""
TWO_ASSET_RECORD=""

# Explicit overrides are applied after the selected profile.
OVERRIDE_MODEL_ID=""
OVERRIDE_HF_REPO=""
OVERRIDE_REVISION=""
OVERRIDE_ARTIFACT_NAME=""
OVERRIDE_DIM=""
OVERRIDE_POOLING=""
OVERRIDE_QUERY_PREFIX="__UNSET__"
OVERRIDE_DOC_PREFIX="__UNSET__"
OVERRIDE_WINDOW_WORDS=""
OVERRIDE_OVERLAP_DIVISOR=""
OVERRIDE_MAX_SPANS=""
OVERRIDE_MAX_SEQUENCE=""
APPLE_MANIFEST=""
ONNX_MANIFEST=""
APPLE_LAYOUT=""

# The option parser, the profiles and the output-root check live beside this entry in build-all.d/,
# found from this script's own location, never the caller's working directory.
source "$(dirname "${BASH_SOURCE[0]}")/build-all.d/usage.sh"
source "$(dirname "${BASH_SOURCE[0]}")/build-all.d/parse-args.sh"
source "$(dirname "${BASH_SOURCE[0]}")/build-all.d/profile.sh"

[ -n "$OVERRIDE_MODEL_ID" ] && MODEL_ID="$OVERRIDE_MODEL_ID"
[ -n "$OVERRIDE_HF_REPO" ] && HF_REPO="$OVERRIDE_HF_REPO"
[ -n "$OVERRIDE_REVISION" ] && REVISION="$OVERRIDE_REVISION"
[ -n "$OVERRIDE_ARTIFACT_NAME" ] && ARTIFACT_NAME="$OVERRIDE_ARTIFACT_NAME"
[ -n "$OVERRIDE_DIM" ] && DIM="$OVERRIDE_DIM"
[ -n "$OVERRIDE_POOLING" ] && POOLING="$OVERRIDE_POOLING"
[ "$OVERRIDE_QUERY_PREFIX" != "__UNSET__" ] && QUERY_PREFIX="$OVERRIDE_QUERY_PREFIX"
[ "$OVERRIDE_DOC_PREFIX" != "__UNSET__" ] && DOC_PREFIX="$OVERRIDE_DOC_PREFIX"
[ -n "$OVERRIDE_WINDOW_WORDS" ] && WINDOW_WORDS="$OVERRIDE_WINDOW_WORDS"
[ -n "$OVERRIDE_OVERLAP_DIVISOR" ] && OVERLAP_DIVISOR="$OVERRIDE_OVERLAP_DIVISOR"
[ -n "$OVERRIDE_MAX_SPANS" ] && MAX_SPANS="$OVERRIDE_MAX_SPANS"
[ -n "$OVERRIDE_MAX_SEQUENCE" ] && MAX_SEQUENCE="$OVERRIDE_MAX_SEQUENCE"

if [ -z "$ONNX_MANIFEST" ]; then
  if [ -n "$ONNX_SOURCE" ] || [ "$ONNX_ONLY" -eq 1 ]; then
    echo "profile $PROFILE has no ONNX manifest here; --onnx-source and --onnx-only are for the minilm profile" >&2
    exit 2
  fi
else
  if [ -z "$ONNX_SOURCE" ]; then
    echo "profile $PROFILE builds its ONNX package from --onnx-source (the pinned lab artifact directory)" >&2
    exit 2
  fi
  if [ -z "${ONNX_PYTHON:-}" ]; then
    echo "ONNX_PYTHON must name a python with the onnx package installed (the ONNX import loads the graph)" >&2
    exit 2
  fi
fi

if [ "$APPLE_LAYOUT" = "two-asset" ] && [ -z "$TWO_ASSET_EXPORT" ]; then
  echo "profile $PROFILE ships a two-asset Apple artifact; pass --two-asset-export PREFIX and --two-asset-record FILE" >&2
  exit 2
fi

source "$(dirname "${BASH_SOURCE[0]}")/build-all.d/output-root.sh"

VOCAB_FILE="$SCRIPT_DIR/vocab/vocab.txt"
if [ -n "$ONNX_MANIFEST" ]; then
  source "$(dirname "${BASH_SOURCE[0]}")/build-all.d/onnx-package.sh"
fi

if [ "$ONNX_ONLY" -eq 0 ]; then
  echo "=== Laying out and verifying the Apple artifact (Core AI) ==="
  if [ -n "$TWO_ASSET_EXPORT" ]; then
    source "$(dirname "${BASH_SOURCE[0]}")/build-all.d/pack-two-asset.sh"
  else
    if [ -z "${COREAI_PYTHON:-}" ]; then
      echo "COREAI_PYTHON must name the Core AI PyTorch environment's python (coreai-torch installed)" >&2
      exit 2
    fi
    if [ -z "$SOURCE_DIR" ]; then
      echo "the Core AI export needs --source-dir (a verified local snapshot)" >&2
      exit 2
    fi
    COREAI_ARGS=(
      --kind "$KIND"
      --source-dir "$SOURCE_DIR"
      --output-dir "$OUTPUT_ROOT/apple"
      --artifact-name "$ARTIFACT_NAME"
      --max-sequence "$MAX_SEQUENCE"
      --vocab "$VOCAB_FILE"
      --manifest "$APPLE_MANIFEST"
    )
    [ "$KIND" = "encoder" ] && COREAI_ARGS+=(--dim "$DIM" --pooling "$POOLING")
    [ "$FORCE" -eq 1 ] && COREAI_ARGS+=(--force)
    "$COREAI_PYTHON" "$SCRIPT_DIR/export-coreai.py" "${COREAI_ARGS[@]}"
  fi
  "$PYTHON_BIN" "$SCRIPT_DIR/manifest_tools.py" check-apple-vocab --manifest "$APPLE_MANIFEST" --vocab "$VOCAB_FILE"
fi

echo "=== Encoder artifacts complete ==="
echo "model: $MODEL_ID @ $REVISION"
if [ "$ONNX_ONLY" -eq 0 ]; then
  echo "apple: $OUTPUT_ROOT/apple"
  echo "apple manifest: $APPLE_MANIFEST"
fi
if [ -n "$ONNX_MANIFEST" ]; then
  echo "onnx: $OUTPUT_ROOT/onnx"
  echo "onnx tarball: $ONNX_TARBALL"
  echo "onnx manifest: $ONNX_MANIFEST"
fi
