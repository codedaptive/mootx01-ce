#[cfg(feature = "test-seams")]
#[path = "seam_set_aside_build_hold.rs"]
mod seam_set_aside_build_hold;

use super::{AsideBuildOutcome, InvertedIndexStore};
use crate::{BM25ResidentIndex, engine::BM25RebuildOutcome};
use persistence_kit::StorageResult;

impl InvertedIndexStore {
    pub fn seam_start_rebuild_duty(
        self: &std::sync::Arc<Self>,
        queue: std::sync::Arc<queuekit::QueueKit<queuekit::PersistenceKitBackend>>,
        gate: Option<std::sync::Arc<dyn queuekit::QueueClaimGate>>,
    ) -> std::sync::Arc<crate::bm25_rebuild_duty::BM25RebuildDuty> {
        crate::bm25_rebuild_duty::BM25RebuildDuty::start(queue, gate, self.clone())
    }

    pub fn seam_build_aside(&self, may_continue: &mut dyn FnMut() -> bool) -> StorageResult<AsideBuildOutcome> {
        self.build_aside(may_continue)
    }

    pub fn seam_catch_up_and_publish(&self, index: BM25ResidentIndex, token: u64) -> bool {
        self.catch_up_and_publish(index, token)
    }

    pub fn seam_run_rebuild_duty(&self, may_continue: &mut dyn FnMut() -> bool) -> StorageResult<BM25RebuildOutcome> {
        self.run_rebuild_duty(may_continue)
    }
}

impl BM25ResidentIndex {
    pub fn seam_passes_rebuild_bound(&self) -> bool { self.passes_rebuild_bound() }
}
