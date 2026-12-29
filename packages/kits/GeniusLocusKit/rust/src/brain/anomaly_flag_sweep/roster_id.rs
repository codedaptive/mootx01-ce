// brain/anomaly_flag_sweep/roster_id.rs — the checkpoint row id of one
// container's roster.

use queuekit::JobId;

pub(crate) fn roster_id(container_node_id: &str) -> JobId {
    JobId(container_node_id.to_lowercase())
}
