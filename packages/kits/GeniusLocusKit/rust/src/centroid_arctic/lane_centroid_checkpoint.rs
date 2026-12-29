// centroid_arctic/lane_centroid_checkpoint.rs — one (container, lane) centroid checkpoint and its keys and
// revisions.

use corpus_kit::content_digest;
use serde::{Deserialize, Serialize};

use super::checkpoint_keys::ARCTIC_REVISION_LABEL;
/// One (container, lane) centroid: the running sum and counts of the lane's
/// members, never the members themselves. Each member is its own
/// `LaneMemberRow`, so the row stays the same size however many drawers the
/// container holds and a fold reads and writes only what its batch touches.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LaneCentroidCheckpoint {
    pub(super) node_id: String, pub(super) model_id: String, pub(super) model_version: String,
    pub(super) generation: i64,
    /// Raised each time the lane restarts from nothing (emptied, retired on a new
    /// span generation, rebuilt). A member row belongs to the lane only while its
    /// incarnation equals this one, so a restart never has to find and delete the
    /// rows of the incarnation before it; they are inert and are deleted when a
    /// later fold of their source meets them.
    pub(super) incarnation: i64,
    pub(super) accumulator: corpus_kit::IncrementalCentroid,
    /// The Arctic tokens (`"<id>:<parent>:<content version>:<spans>"`) of the
    /// members that carry a content version. The legacy Arctic container
    /// checkpoint publishes their revision, which the container query recomputes
    /// from today's drawers (`ContainerCohort::revision`).
    pub(super) arctic: corpus_kit::SourceSetDigest,
}
impl LaneCentroidCheckpoint {
    /// Every lane checkpoint id starts with this; the legacy container checkpoints are keyed by
    /// bare node id and never match it.
    pub(super) const KEY_PREFIX: &'static str = "lane:";
    /// The checkpoint id of the (container, lane) pair; a keyed read computes it before the
    /// checkpoint exists. `node_id` is the lowercased container UUID.
    pub(super) fn key_for(node_id: &str, space_id: &str) -> String { format!("{}{}", Self::KEY_PREFIX, content_digest(&format!("{node_id}|{space_id}"))) }
    /// The published container vector's revision: the member set's order-independent digest in
    /// this space (`IncrementalCentroid::revision`).
    pub(super) fn revision(&self) -> String { self.accumulator.revision() }
    /// The legacy Arctic container checkpoint's revision.
    pub(super) fn arctic_revision(&self) -> String { self.arctic.revision(ARCTIC_REVISION_LABEL) }
}
