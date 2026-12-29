//! `take_dream_hlc_for_testing`: the read side of the dream runner's HLC test seam.
//! Compiled only under the dev-only `test-seams` feature.

use substrate_types::hlc::HLCGenerator;

use super::dream_hlc::DREAM_HLC;

/// Take the parked generator, leaving none behind.
pub(super) fn take_dream_hlc_for_testing() -> Option<HLCGenerator> {
    DREAM_HLC.with(|slot| slot.borrow_mut().take())
}
