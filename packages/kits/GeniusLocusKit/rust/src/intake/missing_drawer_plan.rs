use std::sync::Arc;

use corpus_kit::{ContentIndexJob, CorpusContentEngine};

use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

/// The missing drawers one `plan_missing_drawers` sweep found, queued one pass
/// at a time by `enqueue_missing_pass` and rolled up once by
/// `finish_missing_drawers`. It borrows no coordinator, so a caller can drop
/// its lock between passes.
pub struct MissingDrawerPlan {
    pub(super) handle: EstateHandle,
    pub(super) corpus: Arc<CorpusContentEngine>,
    pub(super) jobs: Vec<(ContentIndexJob, i64)>,
    pub(super) among: Option<Vec<String>>,
    pub(super) per_pass: usize,
    pub(super) next_pass: usize,
    pub(super) total: usize,
    pub(super) write_instant_millis: i64,
}

impl MissingDrawerPlan {
    pub(super) fn ensure_open(&self, coord: &EstateCoordinator) -> Result<(), VerbDispatchError> {
        let same_corpus = coord
            .corpus_for(&self.handle)
            .is_some_and(|corpus| Arc::ptr_eq(&corpus, &self.corpus));
        if coord.estate_for(&self.handle).is_ok() && same_corpus {
            return Ok(());
        }
        Err(VerbDispatchError::EstateNotOpen { estate_uuid: self.handle.estate_uuid })
    }
}
