use super::{AsideBuildOutcome, InvertedIndexStore};
use crate::engine::BM25RebuildOutcome;
use persistence_kit::{ResidencyHint, StorageResult};
use std::sync::atomic::Ordering;

impl InvertedIndexStore {
    pub(crate) fn run_rebuild_duty(&self, may_continue: &mut dyn FnMut() -> bool) -> StorageResult<BM25RebuildOutcome> {
        if self.storage.configuration().residency_hint == ResidencyHint::DiskBacked
            || (!self.drop_pending.load(Ordering::Acquire)
                && self.lock_resident().as_ref().is_some_and(|index| !index.passes_rebuild_bound()))
        {
            return Ok(BM25RebuildOutcome::NotNeeded);
        }
        Ok(match self.build_aside(may_continue)? {
            AsideBuildOutcome::Busy => BM25RebuildOutcome::Busy,
            AsideBuildOutcome::Refused => BM25RebuildOutcome::Refused,
            AsideBuildOutcome::GaveWay => BM25RebuildOutcome::GaveWay,
            AsideBuildOutcome::Built(index, token) => {
                if self.catch_up_and_publish(index, token) {
                    BM25RebuildOutcome::Swapped
                } else if self.refused_token.load(Ordering::Acquire) == token {
                    BM25RebuildOutcome::Refused
                } else {
                    BM25RebuildOutcome::ReplayFailed
                }
            }
        })
    }
}
