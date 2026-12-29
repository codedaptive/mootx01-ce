ONNX_TARBALL="$OUTPUT_ROOT/$MODEL_ID-onnx.tar.gz"

echo "=== Importing, verifying and packing the ONNX package ==="
"$ONNX_PYTHON" "$SCRIPT_DIR/import-onnx-source.py" \
  --manifest "$ONNX_MANIFEST" --source-dir "$ONNX_SOURCE" --vocab "$VOCAB_FILE" \
  --output-dir "$OUTPUT_ROOT/onnx"
"$PYTHON_BIN" "$SCRIPT_DIR/manifest_tools.py" verify \
  --manifest "$ONNX_MANIFEST" --root "$OUTPUT_ROOT/onnx" --platform onnx \
  --model-id "$MODEL_ID" \
  --hf-repo "$HF_REPO" \
  --revision "$REVISION" \
  --dim "$DIM" \
  --pooling "$POOLING" \
  --query-prefix "$QUERY_PREFIX" \
  --doc-prefix "$DOC_PREFIX" \
  --window-words "$WINDOW_WORDS" \
  --overlap-divisor "$OVERLAP_DIVISOR" \
  --max-spans "$MAX_SPANS" \
  --max-sequence "$MAX_SEQUENCE"
"$PYTHON_BIN" "$SCRIPT_DIR/manifest_tools.py" pack-onnx \
  --root "$OUTPUT_ROOT/onnx" --artifact "$ARTIFACT_NAME" --tarball "$ONNX_TARBALL"
