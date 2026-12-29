/// UDC sentinel for items without a pre-classified code. "000" signals
/// the GLK capture seam to classify via EideticLib on ingestion.
pub(super) const FALLBACK_UDC: &str = "000";
