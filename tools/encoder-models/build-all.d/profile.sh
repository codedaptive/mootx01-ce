# Sourced by build-all.sh: sets the selected profile's model identity, encoder settings and
# default manifests.

case "$PROFILE" in
  arctic)
    MODEL_ID="arctic-embed-s-w60"
    HF_REPO="Snowflake/snowflake-arctic-embed-s"
    REVISION="e596f507467533e48a2e17c007f0e1dacc837b33"
    ARTIFACT_NAME="ArcticEmbedS"
    DIM=384
    POOLING="cls"
    QUERY_PREFIX="Represent this sentence for searching relevant passages: "
    DOC_PREFIX=""
    WINDOW_WORDS=60
    OVERLAP_DIVISOR=2
    MAX_SPANS=32
    MAX_SEQUENCE=512
    APPLE_LAYOUT="two-asset"
    : "${APPLE_MANIFEST:=$SCRIPT_DIR/encoder-models-arctic-v2-apple.json}"
    ;;
  minilm)
    MODEL_ID="minilm-l6-v2-w60"
    HF_REPO="sentence-transformers/all-MiniLM-L6-v2"
    REVISION="1110a243fdf4706b3f48f1d95db1a4f5529b4d41"
    ARTIFACT_NAME="MiniLM-L6-v2"
    DIM=384
    POOLING="mean"
    QUERY_PREFIX=""
    DOC_PREFIX=""
    WINDOW_WORDS=60
    OVERLAP_DIVISOR=2
    MAX_SPANS=32
    MAX_SEQUENCE=256
    : "${APPLE_MANIFEST:=$SCRIPT_DIR/encoder-models-minilm-apple.json}"
    : "${ONNX_MANIFEST:=$SCRIPT_DIR/encoder-models-minilm-onnx.json}"
    ;;
  minilm-cross)
    KIND="cross-encoder"
    MODEL_ID="ms-marco-minilm-l6-cross-v1"
    HF_REPO="cross-encoder/ms-marco-MiniLM-L-6-v2"
    REVISION="233902d25c440f23af6f7d6e94d2946bac0bee0a"
    ARTIFACT_NAME="MsMarcoMinilmL6CrossV1"
    MAX_SEQUENCE=512
    APPLE_LAYOUT="two-asset"
    : "${APPLE_MANIFEST:=$SCRIPT_DIR/cross-encoder-models-apple.json}"
    ;;
  *) echo "unknown profile: $PROFILE" >&2; exit 2 ;;
esac
