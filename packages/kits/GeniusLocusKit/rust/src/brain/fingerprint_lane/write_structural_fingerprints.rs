// brain/fingerprint_lane/write_structural_fingerprints.rs — the batched
// structural fingerprint lane write.

use std::sync::Arc;

use substrate_types::fingerprint256::Fingerprint256;
use synapsekit::VectorStore;

use super::{structural_fingerprint, DISTILLATION_LANE_MODEL_ID};

/// Compute the structural fingerprints of a batch of drawers and replace
/// their `distillation-features-v1` lane entries with ONE vector-store write.
///
/// A drawer with empty content or a zero fingerprint (no extracted features)
/// writes nothing. VectorStore absence is non-fatal: the lane is simply dark,
/// matching the estate's semantic-tier wiring. The batch is one
/// `VectorStore::add_vectors` call, not one `add_vector` per drawer: every
/// single-vector write pays a fixed cost against the whole resident array,
/// so a drained batch pays it once. `add_vectors` upserts on
/// (item_id, model_id), so a re-indexed drawer replaces its entry rather
/// than accumulating one per encode. `now` is epoch milliseconds, passed in
/// and never read here.
///
/// Returns the number of lane entries written.
pub fn write_structural_fingerprints(
    vector_store: Option<&Arc<VectorStore>>,
    drawers: &[(&str, &str)],
    now: i64,
) -> Result<usize, synapsekit::SynapseKitError> {
    let Some(vs) = vector_store else { return Ok(0) };
    let mut entries: Vec<(String, Fingerprint256)> = Vec::with_capacity(drawers.len());
    for (drawer_id, content) in drawers {
        if content.is_empty() {
            continue;
        }
        let fingerprint = structural_fingerprint(drawer_id, content);
        if fingerprint == Fingerprint256::ZERO {
            continue;
        }
        entries.push((drawer_id.to_string(), fingerprint));
    }
    if entries.is_empty() {
        return Ok(0);
    }
    vs.add_vectors(&entries, DISTILLATION_LANE_MODEL_ID, "1", now)?;
    Ok(entries.len())
}
