use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use persistence_kit::test_support::{FaultCell, FaultingStorage};
use persistence_kit::StorageError;

use crate::theta_retrain_duty_claim_support::{Estate, NOW};

fn provider_train_after_retrain(deterministic: bool, limited: bool, expected_completed: bool, expected_basis_owed: bool) {
    let estate = if deterministic { Estate::deterministic(8) } else { Estate::new() };
    {
        let coord = estate.coord.lock().unwrap();
        let corpus = coord.corpus_for(&estate.handle).unwrap();
        corpus.reconcile_configured_providers(NOW).unwrap();
        assert!(corpus.provider_train_owed().unwrap());
        assert_eq!(coord.basis_retrain_owed(&estate.handle).unwrap(), !deterministic);
    }
    estate.budget(limited);
    let metrics = estate.tick_theta();
    assert_eq!(metrics.iter().any(|m| m == "neuronkit.dream.theta_retrain"), expected_completed, "{metrics:?}");
    assert_eq!(metrics.iter().any(|m| m == "neuronkit.dream.theta_retrain_degraded"), !expected_completed, "{metrics:?}");
    let coord = estate.coord.lock().unwrap();
    assert!(!coord.corpus_for(&estate.handle).unwrap().provider_train_owed().unwrap());
    assert_eq!(coord.basis_retrain_owed(&estate.handle).unwrap(), expected_basis_owed);
}

macro_rules! provider_train_cases {
    ($( $name:ident: $deterministic:expr, $limited:expr, $completed:expr, $basis_owed:expr; )*) => {
        $(#[test] fn $name() { provider_train_after_retrain($deterministic, $limited, $completed, $basis_owed); })*
    };
}

provider_train_cases! {
    completed: false, false, true, false;
    degraded: false, true, false, true;
    provider_only: true, false, true, false;
}

#[test]
fn provider_failure_after_completed_retrain_reports_one_error() {
    let claims = FaultCell::for_table("vector_rep_claims");
    let estate = Estate::with_models(0, vec![EmbeddingModelConfig::Deterministic],
        |storage| Arc::new(FaultingStorage::new(storage, claims.clone())));
    {
        let coord = estate.coord.lock().unwrap();
        let corpus = coord.corpus_for(&estate.handle).unwrap();
        corpus.reconcile_configured_providers(NOW).unwrap();
        assert!(corpus.provider_train_owed().unwrap());
        coord.record_retrain_outcome(&estate.handle, false);
        assert!(coord.basis_retrain_owed(&estate.handle).unwrap());
    }
    claims.arm(StorageError::BackendUnavailable { reason: "INJECTED_PROVIDER_TRAIN_FAILURE".into() });
    let metrics = estate.tick_theta();
    claims.disarm();
    let outcomes: Vec<&str> = metrics.iter().map(String::as_str)
        .filter(|name| name.starts_with("neuronkit.dream.theta_retrain")).collect();
    assert_eq!(outcomes, ["neuronkit.dream.theta_retrain_error"], "{metrics:?}");
    let coord = estate.coord.lock().unwrap();
    assert!(!coord.basis_retrain_owed(&estate.handle).unwrap(), "the basis retrain must have completed first");
    assert!(coord.corpus_for(&estate.handle).unwrap().provider_train_owed().unwrap(),
        "the failed provider job must stay owed");
}
