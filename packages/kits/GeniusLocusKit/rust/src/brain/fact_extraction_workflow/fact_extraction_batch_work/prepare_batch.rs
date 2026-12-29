// The public batch preparations on `EstateCoordinator`: background, with an
// execution request, and for explicit source IDs.

use super::FactExtractionBatchWork;
use crate::brain::fact_extraction_workflow::failure;
use crate::local_execution_eligibility::*;
use crate::{
    coordinator::{EstateCoordinator, GeniusLocusKitError},
    handle::EstateHandle,
};

impl EstateCoordinator {
    pub fn prepare_fact_extraction_batch(
        &self,
        handle: &EstateHandle,
        limit: usize,
        now: i64,
    ) -> Result<Option<FactExtractionBatchWork>, GeniusLocusKitError> {
        self.prepare_fact_extraction_batch_with_execution(handle,limit,now,LocalExecutionRequest::BackgroundBatch)
    }
    pub fn prepare_fact_extraction_batch_with_execution(&self,handle:&EstateHandle,limit:usize,now:i64,request:LocalExecutionRequest)
        ->Result<Option<FactExtractionBatchWork>,GeniusLocusKitError> {
        self.prepare_fact_extraction_selection(handle,limit,now,request,None)
    }

    /// Bounded explicit selection uses the same duty lease, progress, grounding
    /// and publication path as background work. It never moves the sweep cursor
    /// or pulls unrelated provider-upgrade tickets into the selection.
    pub fn prepare_fact_extraction_for_source_ids(&self,handle:&EstateHandle,source_ids:&[String],now:i64)
        ->Result<Option<FactExtractionBatchWork>,GeniusLocusKitError> {
        if source_ids.is_empty() || source_ids.len()>64 {return Err(failure("explicit fact selection requires 1...64 source IDs"));}
        let mut unique=std::collections::BTreeSet::new();
        for id in source_ids {
            let canonical=uuid::Uuid::parse_str(id).map_err(|_|failure("invalid fact source UUID"))?.to_string();
            if !unique.insert(canonical) {return Err(failure("duplicate fact source UUID"));}
        }
        let estate=self.estate_for_verb(handle).map_err(failure)?;
        for id in source_ids {
            if estate.get_drawers(&[id.as_str()]).map_err(failure)?.is_empty() {
                return Err(failure(format!("selected fact source not found: {id}")));
            }
        }
        self.prepare_fact_extraction_selection(handle,source_ids.len(),now,LocalExecutionRequest::BackgroundBatch,Some(source_ids))
    }
}
