//! `DREAM_HLC`: the per-thread slot behind the dream runner's HLC test seam.
//! Compiled only under the dev-only `test-seams` feature.
//!
//! `set_dream_hlc_for_testing` parks a generator here; `take_dream_hlc_for_testing`
//! removes it when `run_one_dreaming_cycle_with_after_open` opens its estate on the same thread.

use std::cell::RefCell;

use substrate_types::hlc::HLCGenerator;

thread_local! {
    pub(super) static DREAM_HLC: RefCell<Option<HLCGenerator>> = const { RefCell::new(None) };
}
