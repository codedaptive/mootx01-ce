use super::{read_facts_page, FactsBackfillRan, FactsBackfillWork};
use crate::brain::duty_queue::duty_step_may_continue;
use crate::brain::foreground_gate::ForegroundGate;
use crate::coordinator::GeniusLocusKitError;

pub(crate) fn run_facts_backfill(work: &FactsBackfillWork, gate: &ForegroundGate)
    -> Result<FactsBackfillRan, GeniusLocusKitError> {
    if !duty_step_may_continue(gate) {
        return Ok(FactsBackfillRan { facts: Vec::new(), drawers: 0, next: work.after.clone(), gave_way: true, now_ms: work.now_ms });
    }
    read_facts_page(&work.estate, work.after.as_deref(), work.page_size, work.now_ms)
}
