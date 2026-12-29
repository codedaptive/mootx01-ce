// codechi:test rit
//! The reader fault seam is one-shot per cycle: a take for another cycle
//! leaves the fault parked, the matching take removes it.

use genius_locus_kit::VerbDispatchError;
use neuron_kit::rem_cycle_table::RemCycleKind;

use super::take_dream_reader_fault_for_testing;
use crate::dream_runner::set_dream_reader_fault_for_testing;

#[test]
fn take_dream_reader_fault_for_testing_takes_only_the_parked_cycle() {
    let fault = VerbDispatchError::EstateNotOpen { estate_uuid: [3; 16] };
    set_dream_reader_fault_for_testing(RemCycleKind::Theta, fault.clone());
    let rows = [
        (RemCycleKind::Alpha, None),
        (RemCycleKind::Omega, None),
        (RemCycleKind::Theta, Some(fault)),
        (RemCycleKind::Theta, None),
    ];
    for (cycle, expected) in rows {
        assert_eq!(take_dream_reader_fault_for_testing(cycle), expected, "take for {cycle:?}");
    }
}
