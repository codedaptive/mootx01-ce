// codechi:test rit
use genius_locus_kit::GeniusLocusKitError;
use neuron_kit::dreaming_cycle::DreamingPolicyLoadError;

use super::beta_policy_gate;

#[test]
fn beta_policy_gate_skips_only_on_a_failed_read() {
    let cases = [
        ("no failure", None, None),
        (
            "coordinator poisoned",
            Some(DreamingPolicyLoadError::CoordinatorPoisoned),
            Some("mootx01 dream warning: REM-BETA policy restore failed: coordinator lock poisoned — REM-BETA skipped"),
        ),
        (
            "other GLK error",
            Some(DreamingPolicyLoadError::Glk(GeniusLocusKitError::CounterExhausted)),
            Some("mootx01 dream warning: REM-BETA policy restore failed: HLC counter exhausted: the clock cannot mint a later stamp — REM-BETA skipped"),
        ),
    ];

    for (label, failure, expected) in cases {
        assert_eq!(beta_policy_gate(failure.as_ref()).as_deref(), expected, "{label}");
    }
}
