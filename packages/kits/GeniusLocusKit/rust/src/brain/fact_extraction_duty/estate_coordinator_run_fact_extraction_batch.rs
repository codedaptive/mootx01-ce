// brain/fact_extraction_duty/estate_coordinator_run_fact_extraction_batch.rs —
// the coordinator's prepare-and-run fact-extraction batch entries.

use super::FactExtractionBatchResult;
use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Compatibility entry; production prepares under the coordinator lock and
    /// runs the returned work after releasing it.
    pub fn run_fact_extraction_batch(&self, handle: &EstateHandle, limit: usize, now: i64)
        -> Result<FactExtractionBatchResult, GeniusLocusKitError> {
        self.run_fact_extraction_batch_with_execution(handle,limit,now,crate::local_execution_eligibility::LocalExecutionRequest::BackgroundBatch)
    }
    pub fn run_fact_extraction_batch_with_execution(&self,handle:&EstateHandle,limit:usize,now:i64,
        request:crate::local_execution_eligibility::LocalExecutionRequest)->Result<FactExtractionBatchResult,GeniusLocusKitError> {
        let result = match self.prepare_fact_extraction_batch_with_execution(handle, limit, now, request)? {
            Some(work) => work.run()?,
            None => return Ok(FactExtractionBatchResult::default()),
        };
        if result.facts_filed > 0 {
            self.duty_batch_ran(handle, DutyKind::SpanEncode);
            self.note_facts_published(handle)?;
        }
        Ok(result)
    }
}
