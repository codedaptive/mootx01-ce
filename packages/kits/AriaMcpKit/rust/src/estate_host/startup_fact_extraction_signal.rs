use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::DutyKind;

use super::enqueue_signal_duty::enqueue_signal_duty;
use crate::runtime::TypedFactExtractionCycle;

/// Signal 14's (FactExtractionSignal) closure for the startup registration.
///
/// The closure only enqueues the fact-extraction duty (§ DUTY_LIFECYCLE); it
/// never calls `cycle`. The fact duty worker pays the batch off the tick
/// through the cycle in the fact cycle slot, so the signal path runs no model
/// work. A closed estate answers `Ok(0)`, as Swift's `enqueueSignalDuty` does
/// (AriaResident+FactExtractionActivation.swift:80-83).
///
/// `None` unless `fact_on` and a cycle was built: launch's
/// `FactExtractionResolveLatch` reads a registered signal 14 as having an
/// extractor, so with no cycle there is no registration.
pub fn startup_fact_extraction_signal(
    coord: &Arc<Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
    fact_on: bool,
    cycle: Option<&TypedFactExtractionCycle>,
) -> Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>> {
    if !(fact_on && cycle.is_some()) {
        return None;
    }
    let coord = Arc::clone(coord);
    Some(Arc::new(move || enqueue_signal_duty(&coord, &handle, DutyKind::FactExtraction)))
}
