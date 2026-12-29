//! `set_dream_hlc_for_testing`: the dream runner's HLC test seam. Compiled
//! only under the dev-only `test-seams` feature.
//!
//! `run_one_dreaming_cycle_with_after_open` opens its own estate, so a test cannot reach that
//! coordinator. The test parks a generator here first; the next
//! `run_one_dreaming_cycle_with_after_open` on the same thread that opens its estate takes it
//! and installs it as the estate's dreaming HLC before any duty is stamped.

use substrate_types::hlc::HLCGenerator;

use super::dream_hlc::DREAM_HLC;

/// Test seam: the next `run_one_dreaming_cycle_with_after_open` on this thread that opens its
/// estate stamps its duties with `hlc`. One-shot: the first run that opens the
/// estate takes it; a run that returns before the open leaves it parked.
pub fn set_dream_hlc_for_testing(hlc: HLCGenerator) {
    DREAM_HLC.with(|slot| *slot.borrow_mut() = Some(hlc));
}
