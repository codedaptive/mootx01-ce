use super::InvertedIndexStore;
use crate::engine::BM25RebuildScheduling;
use crate::BM25ResidentIndex;
use persistence_kit::ResidencyHint;
use std::sync::{PoisonError, Weak, atomic::Ordering};

impl InvertedIndexStore {
    pub(crate) fn set_rebuild_scheduler(&self, scheduler: Weak<dyn BM25RebuildScheduling>) {
        {
            let mut schedulers = self.schedulers.lock().unwrap_or_else(PoisonError::into_inner);
            schedulers.retain(|weak| weak.strong_count() != 0);
            schedulers.push(scheduler);
        }
        if self.needs_rebuild() {
            self.schedule_rebuild();
        }
    }

    pub(crate) fn needs_rebuild(&self) -> bool {
        self.drop_pending.load(Ordering::Acquire)
            || self.lock_resident().as_ref().is_some_and(BM25ResidentIndex::passes_rebuild_bound)
    }

    pub(crate) fn detach_rebuild_scheduler(&self, current: &dyn BM25RebuildScheduling) {
        self.schedulers.lock().unwrap_or_else(PoisonError::into_inner)
            .retain(|weak| weak.strong_count() != 0 && !std::ptr::addr_eq(weak.as_ptr(), current));
    }

    pub(super) fn builds_on_query(&self) -> bool {
        !self.cold_build_done.load(Ordering::Acquire)
            || !self.schedulers.lock().unwrap_or_else(PoisonError::into_inner)
                .iter().any(|weak| weak.strong_count() != 0)
    }

    pub(super) fn schedule_rebuild(&self) {
        let scheduler = self.schedulers.lock().unwrap_or_else(PoisonError::into_inner)
            .iter().find_map(Weak::upgrade);
        if let Some(scheduler) = scheduler { scheduler.schedule_rebuild(); }
    }

    pub(super) fn drop_resident(&self, resident: &mut Option<BM25ResidentIndex>, refused: bool) -> bool {
        *resident = None;
        self.release_resident();
        if self.storage.configuration().residency_hint == ResidencyHint::DiskBacked { return false; }
        if refused { self.refused.store(true, Ordering::Release); }
        self.drop_pending.store(true, Ordering::Release);
        true
    }
}
