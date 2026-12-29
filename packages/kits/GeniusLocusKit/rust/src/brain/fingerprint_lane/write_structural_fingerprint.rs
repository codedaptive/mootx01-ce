// brain/fingerprint_lane/write_structural_fingerprint.rs — the single-drawer
// structural fingerprint lane write.

use std::sync::Arc;

use synapsekit::VectorStore;

use super::write_structural_fingerprints;

/// Compute one drawer's structural fingerprint and replace its
/// `distillation-features-v1` lane entry.
///
/// The single-drawer form of `write_structural_fingerprints`; see it for the
/// construction and the failure contract. A FREE function, not a coordinator
/// method: the drain-stage `on_encoded` callback is a `'static` closure that
/// cannot borrow the coordinator, so the VectorStore is passed explicitly.
/// That is what lets the rider, the seeding path, and the impatient capture
/// path traverse this same call tree. `now` is epoch milliseconds, passed in
/// and never read here.
///
/// Returns true when a lane entry was written (false for no VectorStore,
/// empty content, a zero fingerprint, or a failed vector write).
pub fn write_structural_fingerprint(
    vector_store: Option<&Arc<VectorStore>>,
    drawer_id: &str,
    content: &str,
    now: i64,
) -> bool {
    matches!(
        write_structural_fingerprints(vector_store, &[(drawer_id, content)], now),
        Ok(1)
    )
}
