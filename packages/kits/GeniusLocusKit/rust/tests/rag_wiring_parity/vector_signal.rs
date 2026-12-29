// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::VectorSimilaritySignal;
use genius_locus_kit::SchedulerSignalRouteOutcome as SignalRouteOutcome;

use substrate_types::Fingerprint256;

use super::support::{fire_spec, make_vector_store};

// MARK: - VectorSimilaritySignal parity tests

#[test]
fn signal_emits_real_associate_frames_for_vectors_in_proximity() {
    let store = make_vector_store();

    // Two drawer IDs with identical engrams (Hamming distance 0 < 64).
    let close_engram = Fingerprint256::ZERO;

    store
        .add_vector("drawer-A", &close_engram, "test-v1", "1.0", 0)
        .expect("add drawer-A");
    store
        .add_vector("drawer-B", &close_engram, "test-v1", "1.0", 0)
        .expect("add drawer-B");

    let spec = VectorSimilaritySignal::spec(
        Arc::clone(&store),
        "test-v1".to_string(),
        VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
        VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
        None,
        None, // index_state: None, nothing is tombstoned in this parity test
        None, // edge_checker: None for this parity test
    );
    let report = fire_spec(spec);

    // At least 1 associate + 1 diagnostic for the close pair.
    assert!(
        report.emission_count >= 2,
        "must emit at least one AssociateFrame plus a diagnostic"
    );

    let associate_count = report
        .recent_outcomes
        .iter()
        .filter(|o| {
            matches!(
                o,
                SignalRouteOutcome::Routed { verb }
                | SignalRouteOutcome::RoutedButVerbStubbed { verb }
                if verb == "associate"
            )
        })
        .count();
    assert!(associate_count >= 1, "must emit at least one associate for close vectors");
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(
        report.recent_diagnostics[0].title,
        "vector_similarity.scan.summary"
    );
}

#[test]
fn signal_does_not_emit_associates_for_distant_vectors() {
    let store = make_vector_store();

    // Two drawer IDs with maximum Hamming distance (256).
    let zero = Fingerprint256::ZERO;
    let max = Fingerprint256::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX);

    store
        .add_vector("far-A", &zero, "test-v1", "1.0", 0)
        .expect("add far-A");
    store
        .add_vector("far-B", &max, "test-v1", "1.0", 0)
        .expect("add far-B");

    // Default threshold is 64; distance 256 > 64 → no pairs.
    let spec = VectorSimilaritySignal::spec(
        Arc::clone(&store),
        "test-v1".to_string(),
        VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
        VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
        None,
        None, // index_state: None, nothing is tombstoned in this parity test
        None, // edge_checker: None for this parity test
    );
    let report = fire_spec(spec);

    // Only the scan-summary diagnostic; no associate emissions.
    assert_eq!(
        report.emission_count, 1,
        "distant vectors must produce only the scan-summary diagnostic"
    );
    let associate_count = report
        .recent_outcomes
        .iter()
        .filter(|o| {
            matches!(
                o,
                SignalRouteOutcome::Routed { verb }
                | SignalRouteOutcome::RoutedButVerbStubbed { verb }
                if verb == "associate"
            )
        })
        .count();
    assert_eq!(associate_count, 0, "no associates for distant vectors");
}
