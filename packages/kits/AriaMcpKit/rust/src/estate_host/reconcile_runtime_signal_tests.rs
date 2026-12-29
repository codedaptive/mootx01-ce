// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::brain::signals::{FactExtractionSignal, MaintenanceSignal};
use neuron_kit::autonomic_governor::AutonomicGovernor;

use super::fail_closed_runtime_signals;
use super::reconcile_runtime_signal::reconcile_runtime_signal;
use crate::estate_registry::EstateRegistry;
use crate::test_scratch::ScratchDir;

fn preference_test_governor(scratch: &ScratchDir) -> AutonomicGovernor {
    let registry = EstateRegistry::new_inmemory();
    let base = scratch.path();
    AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&registry.coord),
        registry.default.handle,
        300_000,
        None,
        0,
        base.join("pool"),
        base.join("WordClassTable.json"),
    )
}

#[test]
fn preference_signal_reconciles_on_off_on() {
    let scratch = ScratchDir::new("sec11-reconcile");
    let mut governor = preference_test_governor(&scratch);
    let mut ids = HashMap::new();
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let make_spec = || Some(FactExtractionSignal::spec(Arc::new(|| Ok(0))));

    reconcile_runtime_signal(
        &mut governor,
        &mut ids,
        FactExtractionSignal::SIGNAL_NAME,
        true,
        now,
        make_spec,
    )
    .unwrap();
    assert!(ids.contains_key(FactExtractionSignal::SIGNAL_NAME));
    reconcile_runtime_signal(
        &mut governor,
        &mut ids,
        FactExtractionSignal::SIGNAL_NAME,
        false,
        now,
        || None,
    )
    .unwrap();
    assert!(!ids.contains_key(FactExtractionSignal::SIGNAL_NAME));
    reconcile_runtime_signal(
        &mut governor,
        &mut ids,
        FactExtractionSignal::SIGNAL_NAME,
        true,
        now,
        make_spec,
    )
    .unwrap();
    assert!(ids.contains_key(FactExtractionSignal::SIGNAL_NAME));
}

#[test]
fn preference_read_failure_unregisters_managed_signals() {
    let scratch = ScratchDir::new("sec11-reconcile");
    let mut governor = preference_test_governor(&scratch);
    let mut ids = HashMap::new();
    let now = UNIX_EPOCH + Duration::from_secs(1);
    for name in [
        FactExtractionSignal::SIGNAL_NAME,
        MaintenanceSignal::SIGNAL_NAME,
    ] {
        reconcile_runtime_signal(&mut governor, &mut ids, name, true, now, || {
            Some(FactExtractionSignal::spec(Arc::new(|| Ok(0))))
        })
        .unwrap();
    }
    fail_closed_runtime_signals::fail_closed_runtime_signals(&mut governor, &mut ids);
    assert!(ids.is_empty());
}
