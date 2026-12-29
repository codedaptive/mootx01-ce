// brain/fingerprint_lane.rs — structural fingerprint lane.
//
// The per-item structural fingerprint lane: one `distillation-features-v1`
// SynapseKit entry keyed by the SOURCE drawer id. It is a search structure,
// not a rendering — the no-inference Hamming NN substrate read by the
// structural-fingerprint recall lane (Lane B), by vague recall, and by the
// consolidation cycle's cluster detection.
//
// Writers: the encode rider (`encode_rider::run_encode_rider`, installed by
// `EstateCoordinator::wire_corpus_on_encoded`)
// after each drained batch, the hint-seeding path (`seed_default_wings`)
// after it indexes a hint, and the impatient capture path. All three reach
// `write_structural_fingerprints`, so the lane is populated exactly when a
// drawer becomes searchable in the corpus. The consolidation cycle writes
// the lane for the vague items it creates through the same store call.
//
// Determinism: the fingerprint is a function of (content,
// `DistillationPipeline::default_extractor`) only — identical content gives
// an identical lane entry.

mod distillation_lane_model_id;
mod min_intra_item_units;
mod structural_fingerprint;
mod takes_matrix_path;
mod write_structural_fingerprint;
mod write_structural_fingerprints;

pub use distillation_lane_model_id::DISTILLATION_LANE_MODEL_ID;
pub use min_intra_item_units::MIN_INTRA_ITEM_UNITS;
pub use structural_fingerprint::structural_fingerprint;
pub use takes_matrix_path::takes_matrix_path;
pub use write_structural_fingerprint::write_structural_fingerprint;
pub use write_structural_fingerprints::write_structural_fingerprints;

#[cfg(test)]
mod fingerprint_lane_tests;
