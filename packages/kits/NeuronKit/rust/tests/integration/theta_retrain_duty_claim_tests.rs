mod alpha_retrain_duty_claim_tests;
mod provider_train_after_retrain_tests;
mod retrain_outcome_record_tests;
mod theta_retrain_duty_claim_support;
mod theta_retrain_duty_claim_tick;
mod theta_retrain_enqueue_refusal_tests;

use genius_locus_kit::brain::duty_queue::RetrainBasisReason;
use theta_retrain_duty_claim_support::{Estate, KIND, NOW};

#[test]
fn theta_retrain_skips_when_claim_lease_held_elsewhere() {
    let estate = Estate::new();
    {
        let coord = estate.coord.lock().unwrap();
        assert!(coord.basis_retrain_owed(&estate.handle).unwrap());
        assert!(coord.enqueue_retrain_basis(&estate.handle, RetrainBasisReason::VocabularyDrift, NOW).unwrap());
    }
    let lease = estate.claim_lease();
    assert!(lease.try_acquire(queuekit::wall_now_secs()));
    assert!(estate.coord.lock().unwrap().claim_duty_jobs(&estate.handle, KIND, NOW).unwrap().is_empty());

    let metrics = estate.tick_holding_claim(&mut estate.governor(), 1_700_000_000, &lease);
    assert!(metrics.iter().any(|name| name == "neuronkit.dream.theta_retrain_degraded"),
        "a lease-held skip must report degraded; metrics: {metrics:?}");
    assert!(!metrics.iter().any(|name| name == "neuronkit.dream.theta_retrain"),
        "a lease-held skip must not report a completed retrain; metrics: {metrics:?}");
    assert!(estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap(),
        "a retrain held by another live claimer must not run");
    lease.release();
}

#[test]
fn theta_retrain_skips_when_claim_lease_aged_before_the_tick() {
    let estate = Estate::new();
    {
        let coord = estate.coord.lock().unwrap();
        assert!(coord.basis_retrain_owed(&estate.handle).unwrap());
        assert!(coord.enqueue_retrain_basis(&estate.handle, RetrainBasisReason::VocabularyDrift, NOW).unwrap());
    }
    let lease = estate.claim_lease();
    // A lease stamped 16 seconds ago models waiting over the 15-second TTL for TELEMETRY_LOCK; the tick re-stamps it once it holds the lock.
    assert!(lease.try_acquire(queuekit::wall_now_secs() - 16.0));

    let metrics = estate.tick_holding_claim(&mut estate.governor(), 1_700_000_000, &lease);
    assert!(metrics.iter().any(|name| name == "neuronkit.dream.theta_retrain_degraded"),
        "a lease-held skip must report degraded; metrics: {metrics:?}");
    assert!(!metrics.iter().any(|name| name == "neuronkit.dream.theta_retrain"),
        "a lease-held skip must not report a completed retrain; metrics: {metrics:?}");
    assert!(estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap(),
        "a retrain held by another live claimer must not run");
    lease.release();
}

