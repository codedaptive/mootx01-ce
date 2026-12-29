# Sourced by build-all.sh for --two-asset-export: packs the pair as the Apple artifact through manifest_tools.

PACK_ARGS=(
  --export "$TWO_ASSET_EXPORT"
  --artifact-name "$ARTIFACT_NAME"
  --vocab "$VOCAB_FILE"
  --output-dir "$OUTPUT_ROOT/apple"
  --manifest "$APPLE_MANIFEST"
)
[ -n "$TWO_ASSET_RECORD" ] && PACK_ARGS+=(--export-record "$TWO_ASSET_RECORD")
[ "$FORCE" -eq 1 ] && PACK_ARGS+=(--force)
"${COREAI_PYTHON:-$PYTHON_BIN}" "$SCRIPT_DIR/manifest_tools.py" pack-two-asset "${PACK_ARGS[@]}"
