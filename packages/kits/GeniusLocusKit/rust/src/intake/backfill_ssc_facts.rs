use super::verb_fail::verb_fail;
use super::{facts_backfill_page_size, read_facts_page, write_facts_backfill};
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    pub fn backfill_ssc_facts(&self, handle: &EstateHandle, now_ms: i64) -> Result<usize, VerbDispatchError> {
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        let page_size = facts_backfill_page_size();
        let mut after: Option<String> = None;
        let mut written = 0usize;
        loop {
            let ran = read_facts_page(estate, after.as_deref(), page_size, now_ms).map_err(|e| verb_fail("backfillSSCFacts", e.to_string()))?;
            written += write_facts_backfill(estate, &ran).map_err(|e| verb_fail("backfillSSCFacts", e.to_string()))?;
            match ran.next {
                Some(next) => after = Some(next),
                None => return Ok(written),
            }
        }
    }
}
