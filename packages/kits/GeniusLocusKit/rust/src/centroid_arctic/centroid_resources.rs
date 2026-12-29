// centroid_arctic/centroid_resources.rs — the handles a container-centroid fold runs on, taken from the
// coordinator so a fold never re-enters it.

use std::collections::BTreeMap;

use queuekit::{CheckpointPrecondition, JobId, QueueCheckpointWrite};
use substrate_types::hlc::HLC;

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use super::checkpoint_keys::member_stream;
use super::lane_member_row::LaneMemberRow;

pub(super) struct CentroidResources {
    pub(super) estate: locus_kit::estate::Estate,
    pub(super) vectors: std::sync::Arc<synapsekit::VectorStore>,
    pub(super) checkpoints: std::sync::Arc<queuekit::QueueCheckpointStore>,
    pub(super) arctic_model: Option<String>,
    /// Shared with `EstateCoordinator::centroid_checkpoint_rows_read`.
    pub(super) rows_read: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// Shared with `EstateCoordinator::centroid_checkpoint_bytes`.
    pub(super) bytes_read: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub(super) bytes_written: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// Shared with `EstateCoordinator::centroid_commit_losses_for_tests`.
    pub(super) commit_losses: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// Shared with `EstateCoordinator::centroid_dirty_marker_rivals_for_tests`.
    pub(super) dirty_marker_rivals: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<crate::CentroidDirtyMarkerRival>>>,
    /// The host's rebuild heartbeat (`set_centroid_rebuild_progress_observer`).
    pub(super) progress: Option<crate::coordinator::CentroidRebuildProgressObserver>,
    /// The estate's CorpusKit tombstone filter. The rebuild drops tombstoned
    /// drawers before it folds their contributions, so the checkpoint matches
    /// the cohort `container_cohorts` builds at query time.
    pub(super) live: crate::live_content_filter::LiveContentFilter,
}

impl EstateCoordinator {
    pub(super) fn centroid_resources(&self, handle: &EstateHandle) -> Result<CentroidResources, SignalReadError> {
        Ok(CentroidResources {
            estate: self.estate_for(handle).map_err(signal_underlying)?.clone(),
            vectors: self.vector_store_for(handle).ok_or_else(|| signal_underlying("no vector store"))?.clone(),
            checkpoints: std::sync::Arc::new(self.fact_checkpoints(handle).map_err(signal_underlying)?),
            arctic_model: self.registered_span_encoder(handle).map(|e| e.spec().model_id.clone()),
            rows_read: self.centroid_rows_read.clone(),
            bytes_read: self.centroid_bytes_read.clone(),
            bytes_written: self.centroid_bytes_written.clone(),
            commit_losses: self.centroid_commit_losses_for_tests.clone(),
            dirty_marker_rivals: self.centroid_dirty_marker_rivals_for_tests.clone(),
            progress: self.centroid_rebuild_progress_observers.borrow().get(handle).cloned(),
            live: self.live_content_filter(handle),
        })
    }
}

impl CentroidResources {
    pub(super) fn mark_container_centroids_dirty(&self, _handle: &EstateHandle, now_millis: i64) -> Result<(), SignalReadError> {
        crate::mark_container_centroids_dirty::mark_container_centroids_dirty(&self.checkpoints, now_millis,
            &self.dirty_marker_rivals)
    }
    /// Commit and clear pending member rows ahead of their lane rows (rebuild only).
    pub(super) fn commit_member_rows(&self, rows: &mut BTreeMap<String, Option<LaneMemberRow>>, stamp: HLC) -> Result<(), SignalReadError> {
        let mut writes = Vec::with_capacity(rows.len());
        for (id, row) in std::mem::take(rows) {
            let payload = row.as_ref().map(serde_json::to_vec).transpose().map_err(signal_underlying)?;
            self.bytes_written.fetch_add(payload.as_ref().map_or(0, Vec::len), std::sync::atomic::Ordering::Relaxed);
            writes.push(QueueCheckpointWrite { id: JobId(id), stream: member_stream(), precondition: CheckpointPrecondition::None, payload });
        }
        if !self.checkpoints.commit(&writes, stamp).map_err(signal_underlying)? { return Err(signal_underlying("centroid member rows raced")); }
        Ok(())
    }
}
