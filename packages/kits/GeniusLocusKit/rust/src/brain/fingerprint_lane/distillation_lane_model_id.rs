// brain/fingerprint_lane/distillation_lane_model_id.rs — the SynapseKit model
// ID of the structural fingerprint lane.

/// SynapseKit model ID for the structural fingerprint lane. Keyed by the
/// SOURCE drawer id. The string is a storage key persisted in every estate,
/// so it is never renamed.
pub const DISTILLATION_LANE_MODEL_ID: &str = "distillation-features-v1";
