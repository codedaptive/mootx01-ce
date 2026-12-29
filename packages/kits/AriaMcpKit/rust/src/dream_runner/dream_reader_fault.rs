//! `DREAM_READER_FAULT`: the per-thread slot behind the dream runner's REM
//! reader fault seam. Compiled only under the dev-only `test-seams` feature.
//!
//! `set_dream_reader_fault_for_testing` parks a cycle and an error here;
//! `take_dream_reader_fault_for_testing` removes it when `open_dream_reader`
//! builds the reader for that cycle on the same thread.

use std::cell::RefCell;

use genius_locus_kit::VerbDispatchError;
use neuron_kit::rem_cycle_table::RemCycleKind;

thread_local! {
    pub(super) static DREAM_READER_FAULT: RefCell<Option<(RemCycleKind, VerbDispatchError)>> =
        const { RefCell::new(None) };
}
