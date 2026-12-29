//! `mark_container_centroids_dirty`: swaps a fresh `dirty:<uuid>` token into the
//! container-centroid refresh marker, retrying while a settle cleans it.
use super::dirty_marker_raced::DIRTY_MARKER_RACED;
use crate::centroid_arctic::{refresh_id, refresh_stream};
use crate::centroid_dirty_marker_rival::CentroidDirtyMarkerRival;
use crate::signal_read::{signal_underlying, SignalReadError};
use queuekit::QueueCheckpointStore;
use std::collections::VecDeque;
use std::sync::Mutex;
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// Attempts before the marker write gives up: each one reads the marker and swaps from it.
const DIRTY_MARKER_ATTEMPTS: usize = 4;

/// Leave the refresh marker dirty, so the estate is owed a rebuild: swap a fresh `dirty:<uuid>`
/// token over the token read. When the swap loses, the marker is read again. A token other than
/// `clean` stands and the estate is owed, so the call succeeds: the only writers of `clean` are a
/// settle (over a token that is not clean) and the born-empty note (over no token), so any other
/// token newer than our read was written after the caller's commit and owes it a rebuild just as
/// ours would. Only a marker read back as `clean` (a settle cleaned it) sends the call round again,
/// up to `DIRTY_MARKER_ATTEMPTS` times. Each attempt first applies the front of `rivals`, if any,
/// as the concurrent writer.
pub(crate) fn mark_container_centroids_dirty(checkpoints: &QueueCheckpointStore, now_millis: i64,
    rivals: &Mutex<VecDeque<CentroidDirtyMarkerRival>>) -> Result<(), SignalReadError> {
    let stamp = HLC { physical_time: now_millis, logical_count: 0, node_id: 0 };
    for _ in 0..DIRTY_MARKER_ATTEMPTS {
        let old = checkpoints.read(&refresh_id(), &refresh_stream()).map_err(signal_underlying)?;
        if let Some(rival) = rivals.lock().unwrap_or_else(|p| p.into_inner()).pop_front() {
            let payload = match rival {
                CentroidDirtyMarkerRival::Dirty => format!("dirty:{}", Uuid::new_v4()),
                CentroidDirtyMarkerRival::Clean => "clean".to_string(),
            };
            checkpoints.compare_and_swap(&refresh_id(), &refresh_stream(), old.as_deref(),
                payload.as_bytes(), stamp).map_err(signal_underlying)?;
        }
        if checkpoints.compare_and_swap(&refresh_id(), &refresh_stream(), old.as_deref(),
            format!("dirty:{}", Uuid::new_v4()).as_bytes(), stamp).map_err(signal_underlying)? { return Ok(()); }
        let current = checkpoints.read(&refresh_id(), &refresh_stream()).map_err(signal_underlying)?;
        if current.as_deref() != Some(&b"clean"[..]) { return Ok(()); }
    }
    Err(SignalReadError::Underlying(DIRTY_MARKER_RACED.into()))
}
