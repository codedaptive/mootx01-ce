use super::{facts_backfill_page_size, FactsBackfillWork};
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn prepare_facts_backfill_work(&self, handle: &EstateHandle, now_ms: i64)
        -> Result<FactsBackfillWork, VerbDispatchError> {
        Ok(FactsBackfillWork {
            estate: self.estate_for_verb(handle)?.clone(),
            after: self.facts_backfill_cursors.borrow().get(handle).cloned(),
            page_size: facts_backfill_page_size(),
            now_ms,
        })
    }
}
