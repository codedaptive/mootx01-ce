//! `set_dream_reader_fault_for_testing`: the dream runner's REM reader fault
//! seam. Compiled only under the dev-only `test-seams` feature.
//!
//! `run_one_dreaming_cycle_with_after_open` opens its own estate and builds its own REM
//! readers, so a test cannot make one reader build fail. The test parks an
//! error here first; the next reader build for that cycle on the same thread
//! fails with it instead of reading the estate.

use genius_locus_kit::VerbDispatchError;
use neuron_kit::rem_cycle_table::RemCycleKind;

use super::dream_reader_fault::DREAM_READER_FAULT;

/// Test seam: the next REM reader build for `cycle` on this thread fails with
/// `error`. One-shot: that build takes it; a build for another cycle leaves it
/// parked. A second call replaces a fault still parked.
pub fn set_dream_reader_fault_for_testing(cycle: RemCycleKind, error: VerbDispatchError) {
    DREAM_READER_FAULT.with(|slot| *slot.borrow_mut() = Some((cycle, error)));
}
