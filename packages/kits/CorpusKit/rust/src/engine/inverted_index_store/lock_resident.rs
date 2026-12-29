use super::InvertedIndexStore;
use crate::BM25ResidentIndex;
use std::sync::{MutexGuard, PoisonError};

impl InvertedIndexStore {
    pub(super) fn lock_resident(&self) -> MutexGuard<'_, Option<BM25ResidentIndex>> {
        self.resident.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
