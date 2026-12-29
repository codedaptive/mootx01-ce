use queuekit::QueueBackend;
use substrate_types::hlc::HLCGenerator;

use crate::theta_retrain_duty_claim_support::{Estate, KIND};

#[test]
fn theta_retrain_enqueue_refusal_reports_error_and_retains_debt() {
    let estate = Estate::new();
    {
        let coord = estate.coord.lock().unwrap();
        assert!(coord.basis_retrain_owed(&estate.handle).unwrap());
        coord.set_dreaming_hlc_for_testing(
            &estate.handle, HLCGenerator::with_state(7, i64::MAX, i32::MAX),
        );
    }

    let metrics = estate.tick_theta();
    assert!(estate.coord.lock().unwrap().basis_retrain_owed(&estate.handle).unwrap());
    let (queue, _) = estate.queue();
    assert_eq!(queue.pending_count_for_stream(&KIND.stream_id()).unwrap(), 0);
    assert_eq!(
        (
            metrics.iter().any(|name| name == "neuronkit.dream.theta_retrain_error"),
            metrics.iter().any(|name| name == "neuronkit.dream.theta_retrain"),
            metrics.iter().any(|name| name == "neuronkit.dream.theta_retrain_degraded"),
        ),
        (true, false, false),
        "metrics: {metrics:?}",
    );
}
