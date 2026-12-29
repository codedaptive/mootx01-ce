use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use intellectus_lib::{Intellectus, NoOpSink};

use super::support::{global_lock, locus_only_params, make_stores, test_owner, CapturingSink};

// MARK: - §1 Disabled gate

/// open emits nothing when monitoring is OFF. Mirrors Swift
/// §1.test_openEmitsNothingWhenDisabled.
#[test]
fn open_emits_nothing_when_disabled() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let _ = coord.provision(
        new_database, store, storage, None,
        test_owner(),
        locus_only_params("test"),
        vec![EmbeddingModelConfig::Deterministic],
    );

    assert_eq!(sink.count(), 0,
        "open must not emit when monitoring is disabled");

    Intellectus::install(Arc::new(NoOpSink));
}

/// close emits nothing when monitoring is OFF. Mirrors Swift
/// §1.test_closeEmitsNothingWhenDisabled.
#[test]
fn close_emits_nothing_when_disabled() {
    let _guard = global_lock();
    // First open with monitoring off, then close with monitoring off.
    Intellectus::set_enabled(false);
    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord.provision(
        new_database, store, storage, None,
        test_owner(),
        locus_only_params("test"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let _ = coord.close(&handle);

    assert_eq!(sink.count(), 0,
        "close must not emit when monitoring is disabled");

    Intellectus::install(Arc::new(NoOpSink));
}

/// provision emits nothing when monitoring is OFF. Mirrors Swift
/// §1.test_provisionEmitsNothingWhenDisabled.
#[test]
fn provision_emits_nothing_when_disabled() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let _ = coord.provision(
        new_database, store, storage, None,
        test_owner(),
        locus_only_params("test"),
        vec![EmbeddingModelConfig::Deterministic],
    );

    assert_eq!(sink.count(), 0,
        "provision must not emit when monitoring is disabled");

    Intellectus::install(Arc::new(NoOpSink));
}

/// quiesce emits nothing when monitoring is OFF. Mirrors Swift
/// §1.test_quiesceEmitsNothingWhenDisabled.
#[test]
fn quiesce_emits_nothing_when_disabled() {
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

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);
    let _ = coord.quiesce(&handle);

    assert_eq!(sink.count(), 0,
        "quiesce must not emit when monitoring is disabled");

    Intellectus::install(Arc::new(NoOpSink));
}
