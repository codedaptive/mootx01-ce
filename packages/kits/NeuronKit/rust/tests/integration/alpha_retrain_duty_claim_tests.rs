use substrate_types::hlc::HLCGenerator;

use crate::theta_retrain_duty_claim_support::Estate;

#[test]
fn alpha_retrain_skips_when_claim_lease_held_elsewhere() {
    let estate = Estate::with_drawers(60);
    let mut governor = estate.governor();
    let baseline = estate.tick(&mut governor, 1_700_000_000);
    assert!(baseline.iter().any(|name| name == "neuronkit.dream.theta_retrain"));
    assert!(!estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap());
    estate.grow_and_recall();
    assert!(estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap());

    let lease = estate.claim_lease();
    let metrics = estate.tick_holding_claim(&mut governor, 1_700_000_060, &lease);
    lease.release();
    assert!(metrics.iter().any(|name| name == "neuronkit.dream.auto_reindex"), "setup: {metrics:?}");
    assert!(estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap(), "retrain must not run");
    assert!(metrics.iter().any(|name| name == "neuronkit.dream.auto_reindex_degraded"), "metrics: {metrics:?}");
    assert!(!metrics.iter().any(|name| name == "neuronkit.dream.auto_reindex_error"), "metrics: {metrics:?}");
}

#[test]
fn alpha_retrain_enqueue_refusal_reports_error_and_retains_debt() {
    let estate = Estate::with_drawers(60);
    let mut governor = estate.governor();
    let baseline = estate.tick(&mut governor, 1_700_000_000);
    assert!(baseline.iter().any(|name| name == "neuronkit.dream.theta_retrain"));
    assert!(!estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap());
    estate.grow_and_recall();
    {
        let coord = estate.coord.lock().unwrap();
        assert!(coord.basis_retrain_owed(&estate.handle).unwrap());
        coord.set_dreaming_hlc_for_testing(&estate.handle, HLCGenerator::with_state(7, i64::MAX, i32::MAX));
    }
    let metrics = estate.tick(&mut governor, 1_700_000_060);
    assert!(metrics.iter().any(|name| name == "neuronkit.dream.auto_reindex"), "setup: {metrics:?}");
    assert!(estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap(), "retrain must not run");
    assert!(metrics.iter().any(|name| name == "neuronkit.dream.auto_reindex_error"), "metrics: {metrics:?}");
    assert!(!metrics.iter().any(|name| name == "neuronkit.dream.auto_reindex_degraded"), "metrics: {metrics:?}");
}
