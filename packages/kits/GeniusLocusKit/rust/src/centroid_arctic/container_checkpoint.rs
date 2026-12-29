// centroid_arctic/container_checkpoint.rs — the legacy Arctic container checkpoint, keyed by bare node id.

use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ContainerCheckpoint {
    pub(super) node_id: String,
    pub(super) model_id: String,
    pub(super) span_generation: i64,
    pub(super) revision: String,
    pub(super) sum: Vec<f32>,
    pub(super) span_count: usize,
    /// Members of the Arctic lane; the query compares it with today's cohort.
    pub(super) distinct_source_count: usize,
}
