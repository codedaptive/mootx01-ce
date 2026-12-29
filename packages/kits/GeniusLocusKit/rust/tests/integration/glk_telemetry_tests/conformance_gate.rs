use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateMountState, GeniusLocusKitError};
use intellectus_lib::{Intellectus, NoOpSink};

use super::support::{global_lock, locus_only_params, make_stores, test_owner, CapturingSink};

// MARK: - §6 Verb error

/// Closing an already-closed estate raises EstateNotOpen but does NOT emit
/// verb_error (routing error, not a verb-surface error). Mirrors Swift
/// §6.test_staleHandleDoesNotEmitVerbError.
#[test]
fn stale_handle_close_does_not_emit_verb_error() {
    let _guard = global_lock();
    Intellectus::set_enabled(false);
    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord.provision(
        new_database, store, storage, None,
        test_owner(),
        locus_only_params("test"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    // First close succeeds.
    coord.close(&handle).unwrap();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    // Second close on the already-closed handle → EstateNotOpen.
    let result = coord.close(&handle);
    assert!(matches!(result, Err(GeniusLocusKitError::EstateNotOpen { .. })),
        "second close must return EstateNotOpen");

    // EstateNotOpen is a routing error, not a verb-surface error.
    // verb_error is only emitted by the verb dispatch path (remap), not
    // by the handle-resolution guard. No metric expected.
    assert_eq!(sink.named_for("geniuslocus.estate.verb_error", &handle).len(), 0,
        "EstateNotOpen from close must NOT emit verb_error; it is a routing error not a verb error");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

// MARK: - §7 Conformance gate

/// Estate state (open_estate_count, mount_state) is identical whether
/// monitoring is ON or OFF. Mirrors Swift §7.test_estateStateIdenticalWithMonitoringOnVsOff.
#[test]
fn estate_state_identical_with_monitoring_on_vs_off() {
    let _guard = global_lock();

    // OFF path.
    Intellectus::set_enabled(false);
    let (token_off, store_off, storage_off) = make_stores();
    let mut coord_off = EstateCoordinator::new();
    let handle_off = coord_off.provision(
        token_off, store_off, storage_off, None,
        test_owner(),
        locus_only_params("off-estate"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    let count_off = coord_off.open_estate_count();
    let mount_off = coord_off.mount_state(&handle_off);

    // ON path.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let (token_on, store_on, storage_on) = make_stores();
    let mut coord_on = EstateCoordinator::new();
    let handle_on = coord_on.provision(
        token_on, store_on, storage_on, None,
        test_owner(),
        locus_only_params("on-estate"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    let count_on = coord_on.open_estate_count();
    let mount_on = coord_on.mount_state(&handle_on);

    assert_eq!(count_off, count_on,
        "open_estate_count must be identical regardless of monitoring state");
    assert_eq!(mount_off, mount_on,
        "mount_state must be identical regardless of monitoring state");
    assert_eq!(mount_on, Some(EstateMountState::Mounted),
        "freshly provisioned estate must be Mounted");

    // ON path emitted metrics.
    assert!(sink.count() > 0,
        "monitoring-on path must emit at least one metric");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// After provision + quiesce, estate is Quiesced regardless of monitoring. Mirrors Swift
/// §7.test_provisionThenQuiesceIsQuiescedRegardlessOfMonitoring.
#[test]
fn provision_then_quiesce_is_quiesced_regardless_of_monitoring() {
    let _guard = global_lock();

    // OFF path.
    Intellectus::set_enabled(false);
    let (token_off, store_off, storage_off) = make_stores();
    let mut coord_off = EstateCoordinator::new();
    let h_off = coord_off.provision(
        token_off, store_off, storage_off, None,
        test_owner(),
        locus_only_params("off-quiesce"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    coord_off.quiesce(&h_off).unwrap();
    let state_off = coord_off.mount_state(&h_off);

    // ON path.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let (token_on, store_on, storage_on) = make_stores();
    let mut coord_on = EstateCoordinator::new();
    let h_on = coord_on.provision(
        token_on, store_on, storage_on, None,
        test_owner(),
        locus_only_params("on-quiesce"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    coord_on.quiesce(&h_on).unwrap();
    let state_on = coord_on.mount_state(&h_on);

    assert_eq!(state_off, state_on,
        "mount_state after quiesce must be identical regardless of monitoring");
    assert_eq!(state_on, Some(EstateMountState::Quiesced));

    // ON path emitted metrics.
    assert!(sink.count() > 0,
        "monitoring-on path must emit at least one metric");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
