//! `take_dream_reader_fault_for_testing`: the read side of the dream runner's
//! REM reader fault seam. Compiled only under the dev-only `test-seams` feature.

use genius_locus_kit::VerbDispatchError;
use neuron_kit::rem_cycle_table::RemCycleKind;

use super::dream_reader_fault::DREAM_READER_FAULT;

/// Take the parked error when it was parked for `cycle`, leaving none behind.
/// A fault parked for another cycle stays parked.
pub(super) fn take_dream_reader_fault_for_testing(cycle: RemCycleKind) -> Option<VerbDispatchError> {
    DREAM_READER_FAULT.with(|slot| {
        let mut slot = slot.borrow_mut();
        match slot.take() {
            Some((parked, error)) if parked == cycle => Some(error),
            other => {
                *slot = other;
                None
            }
        }
    })
}

#[cfg(test)]
#[path = "take_dream_reader_fault_for_testing_tests.rs"]
mod tests;
