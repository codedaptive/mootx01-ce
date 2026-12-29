//! `EstateCoordinator::insert_recall_traces_at`: Insert recall-trace rows at the caller's
//! instant, for maintenance and test seeding of the quiet clock.

use super::*;

impl EstateCoordinator {
    /// Insert recall-trace rows at the caller's instant `now` (epoch
    /// milliseconds), which stamps the source transaction's observer rows.
    /// Each `recalled_at` is stored in the millisecond form (LOCUSKIT_SPEC I-7).
    pub fn insert_recall_traces_at(
        &self,
        handle: &EstateHandle,
        items: &[locus_kit::recall_trace_item::RecallTraceItem],
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .insert_recall_traces_at(items, now)
            .map_err(|e| remap("insertRecallTraces", "", e).into())
    }
}
