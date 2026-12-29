// centroid_arctic/checkpoint_keys.rs — the checkpoint streams, ids and labels the container-centroid
// lanes are stored under.

use queuekit::{JobId, StreamId};

pub(super) fn centroid_stream() -> StreamId { StreamId("p05-container-centroids".into()) }
/// Member rows of the container-centroid lanes, one per (source, lane): see `LaneMemberRow`.
pub(super) fn member_stream() -> StreamId { StreamId("p05-container-members".into()) }
/// Labels the Arctic token set's revision (`SourceSetDigest::revision`).
pub(super) const ARCTIC_REVISION_LABEL: &str = "arctic";
pub(super) fn centroid_id(node_id: &str) -> JobId { JobId(node_id.to_lowercase()) }
pub(crate) fn refresh_stream() -> StreamId { StreamId("p05-container-refresh".into()) }
pub(crate) fn refresh_id() -> JobId { JobId("state".into()) }
pub(super) fn member_id(source_id: &str, lane_key: &str) -> String { format!("{source_id}|{lane_key}") }
pub(super) fn member_prefix(source_id: &str) -> String { format!("{source_id}|") }
