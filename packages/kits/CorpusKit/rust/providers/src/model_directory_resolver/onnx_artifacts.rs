/// The graph directory of the `arctic-embed-s-w60` ONNX export,
/// `onnx_span_inference::artifact_name_for` spelled as a constant because that
/// function exists only with the `onnx` feature; pinned equal by a test.
pub(super) const ARCTIC_ONNX_ARTIFACT: &str = "ArcticEmbedS";
/// `CrossEncoderProfile::minilm_l6().artifact_name()`, likewise.
pub(super) const CROSS_ENCODER_ONNX_ARTIFACT: &str = "MsMarcoMinilmL6CrossV1";
pub(super) const MINILM_ONNX_ARTIFACT: &str = "MiniLM-L6-v2";
