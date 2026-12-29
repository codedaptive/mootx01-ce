// codechi:test rit
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use neuron_kit::dreaming_cycle::DreamingPolicyLoadError;
use neuron_kit::{DreamingDaemon, DreamingPolicy};

use super::run_beta_cycle_entry;

#[test]
fn run_beta_cycle_entry_runs_or_skips_beta() {
    let cases = [
        ("due, no failure", None, None, Some(2_000_000.0)),
        (
            "due, restore failure",
            None,
            Some(DreamingPolicyLoadError::CoordinatorPoisoned),
            None,
        ),
        (
            "not due, restore failure",
            Some(1_999_999.0),
            Some(DreamingPolicyLoadError::CoordinatorPoisoned),
            Some(1_999_999.0),
        ),
    ];

    for (label, last_run, failure, expected) in cases {
        let coord = EstateCoordinator::new();
        let handle = EstateHandle::new([9; 16], 0, 0).unwrap();
        let mut dreaming = DreamingDaemon::new(DreamingPolicy::default());
        let mut state = dreaming.daemon_state();
        state.last_beta_run_epoch_secs = last_run;
        dreaming.restore_state(state);

        run_beta_cycle_entry(&mut dreaming, failure.as_ref(), &coord, &handle, "REM-BETA", 2_000_000.0);
        assert_eq!(dreaming.daemon_state().last_beta_run_epoch_secs, expected, "{label}");
    }
}
