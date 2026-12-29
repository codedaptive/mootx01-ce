use super::{write_facts_backfill, FactsBackfillRan};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn commit_facts_backfill(&self, handle: &EstateHandle, ran: &FactsBackfillRan)
        -> Result<usize, GeniusLocusKitError> {
        let estate = self.estate_for_verb(handle)
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure { reason: e.to_string() })?;
        let written = write_facts_backfill(estate, ran)?;
        let mut cursors = self.facts_backfill_cursors.borrow_mut();
        match &ran.next {
            Some(next) => cursors.insert(*handle, next.clone()),
            None => cursors.remove(handle),
        };
        Ok(written)
    }
}
