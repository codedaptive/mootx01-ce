// codechi:test zit
// autonomic_governor/load_dreaming_policy_tests.rs
//
// Unit test of `load_dreaming_policy`, in memory with no estate.

use super::load_dreaming_policy;
use crate::dreaming_cycle::{DreamingPolicy, DreamingPolicyLoadError, DreamingPolicyStore};

struct FixedReadStore {
    result: Result<Option<DreamingPolicy>, DreamingPolicyLoadError>,
}

impl DreamingPolicyStore for FixedReadStore {
    fn try_load_policy(&self) -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError> {
        self.result.clone()
    }
    fn save_policy(&mut self, _policy: DreamingPolicy) {}
}

#[test]
fn load_dreaming_policy_resolves_each_read_result() {
    // The `DreamingPolicy` defaults from NEURONKIT_INTERFACE, written out by hand.
    let spec_default = DreamingPolicy {
        min_success_rate: 0.6,
        min_confidence: 0.7,
        min_attempts: 3,
        tick_interval_ms: 300_000,
        event_observation_threshold: 1,
        beta_prune_window_secs: 1_209_600.0,
    };
    let stored = DreamingPolicy {
        min_attempts: 9,
        min_confidence: 0.85,
        tick_interval_ms: 45_000,
        ..spec_default
    };
    let rows = [
        ("failed read", Err(DreamingPolicyLoadError::CoordinatorPoisoned), spec_default),
        ("absent policy", Ok(None), spec_default),
        ("stored policy", Ok(Some(stored)), stored),
    ];
    for (label, result, expected) in rows {
        let policy = load_dreaming_policy(&FixedReadStore { result });
        assert_eq!(policy, expected, "{label}");
    }
}
