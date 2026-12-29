// The degrade reason codes a degraded CrossEncoderReport carries; one list of wire values, kept whole.

/// This build carries no cross-encoder runtime (feature `cross-encoder` off).
pub const CAPABILITY_OFF: &str = "capability_off";
/// The directive names a profile this build does not package.
pub const PROFILE_UNKNOWN: &str = "profile_unknown";
/// The model's files are missing or do not match their pinned hash: the
/// lane is off until the model is installed (the check's stderr line says
/// which).
pub const MODEL_UNAVAILABLE: &str = "model_unavailable";
/// The model's files are present but its load failed (out of memory,
/// busy): this rerank is skipped and the load is retried later; the lane
/// is not off.
pub const TEMPORARILY_UNAVAILABLE: &str = "temporarily_unavailable";
/// The request carries no query text to pair spans with.
pub const NO_QUERY_TEXT: &str = "no_query_text";
/// The scorer failed while scoring; the incoming order stands.
pub const SCORER_FAILED: &str = "scorer_failed";
/// The request's lane scores no cross column (hybrid, corpus-only,
/// locus-only); only the UnionBest lane does.
pub const LANE_UNSUPPORTED: &str = "lane_unsupported";
pub const STRICT_SOURCE_UNAVAILABLE: &str = "strict_source_unavailable";
pub const STRICT_PROFILE_MISMATCH: &str = "strict_profile_mismatch";
pub const STRICT_QUERY_INVALID: &str = "strict_query_invalid";
pub const STRICT_TRANSCRIPT_INELIGIBLE: &str = "strict_transcript_ineligible";
pub const STRICT_SPANS_UNAVAILABLE: &str = "strict_spans_unavailable";
pub const STRICT_SPANS_STALE: &str = "strict_spans_stale";
pub const STRICT_PARTIAL_CLASSIFIER: &str = "strict_partial_classifier";
pub const SERVING_STATE_CHANGED: &str = "serving_state_changed";
