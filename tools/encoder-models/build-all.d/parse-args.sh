# Sourced by build-all.sh with no arguments, so the loop reads and shifts build-all.sh's own
# positional parameters.

while [ "$#" -gt 0 ]; do
  case "$1" in
    --profile) need_value "$@"; PROFILE="$2"; shift 2 ;;
    --output-root) need_value "$@"; OUTPUT_ROOT="$2"; shift 2 ;;
    --source-dir) need_value "$@"; SOURCE_DIR="$2"; shift 2 ;;
    --two-asset-export) need_value "$@"; TWO_ASSET_EXPORT="$2"; shift 2 ;;
    --two-asset-record) need_value "$@"; TWO_ASSET_RECORD="$2"; shift 2 ;;
    --allow-network) ALLOW_NETWORK=1; shift ;;
    --onnx-source) need_value "$@"; ONNX_SOURCE="$2"; shift 2 ;;
    --onnx-only) ONNX_ONLY=1; shift ;;
    --force) FORCE=1; shift ;;
    --model-id) need_value "$@"; OVERRIDE_MODEL_ID="$2"; shift 2 ;;
    --hf-repo) need_value "$@"; OVERRIDE_HF_REPO="$2"; shift 2 ;;
    --revision) need_value "$@"; OVERRIDE_REVISION="$2"; shift 2 ;;
    --artifact-name) need_value "$@"; OVERRIDE_ARTIFACT_NAME="$2"; shift 2 ;;
    --dim) need_value "$@"; OVERRIDE_DIM="$2"; shift 2 ;;
    --pooling) need_value "$@"; OVERRIDE_POOLING="$2"; shift 2 ;;
    --query-prefix) need_value "$@"; OVERRIDE_QUERY_PREFIX="$2"; shift 2 ;;
    --doc-prefix) need_value "$@"; OVERRIDE_DOC_PREFIX="$2"; shift 2 ;;
    --window-words) need_value "$@"; OVERRIDE_WINDOW_WORDS="$2"; shift 2 ;;
    --overlap-divisor) need_value "$@"; OVERRIDE_OVERLAP_DIVISOR="$2"; shift 2 ;;
    --max-spans) need_value "$@"; OVERRIDE_MAX_SPANS="$2"; shift 2 ;;
    --max-sequence) need_value "$@"; OVERRIDE_MAX_SEQUENCE="$2"; shift 2 ;;
    --apple-manifest) need_value "$@"; APPLE_MANIFEST="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done
