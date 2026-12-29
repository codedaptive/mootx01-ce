// new_row: the job-table row of a new retained checkpoint.

use crate::{JobId, StreamId};
use persistence_kit::TypedValue as V;
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

use super::checkpoint_key;

/// The job-table row of a new retained checkpoint.
pub(super) fn new_row(id: &JobId, stream: &StreamId, payload: &[u8], stamp: HLC) -> BTreeMap<String, V> {
    BTreeMap::from([
        ("id".into(), V::Text(checkpoint_key(id, stream))),
        ("stream_id".into(), V::Text(stream.0.clone())),
        ("physical_time".into(), V::Int(stamp.physical_time)),
        ("logical_count".into(), V::Int(stamp.logical_count as i64)),
        ("node_id".into(), V::Int(stamp.node_id as i64)),
        ("priority".into(), V::Int(50)),
        // A distinct lifecycle value prevents generic done-receipt cleanup
        // from deleting the only copy of resumable domain progress.
        ("status".into(), V::Text("checkpoint".into())),
        ("payload".into(), V::Blob(payload.to_vec())),
        ("extensions".into(), V::Text("{\"retainedCheckpoint\":true}".into())),
    ])
}
