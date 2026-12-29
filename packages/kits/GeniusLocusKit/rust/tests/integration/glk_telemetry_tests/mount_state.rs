use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use intellectus_lib::{Intellectus, NoOpSink, StatSample};

use super::support::{global_lock, locus_only_params, make_stores, test_owner, CapturingSink};

// MARK: - §2 Mount-state transitions

/// open emits a mounted transition. Mirrors Swift
/// §2.test_openEmitsMountedTransition.
#[test]
fn open_emits_mounted_transition() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let (_new_database, store, _storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let owner = test_owner();
    let handle = coord.open(store, owner, 1, 10).unwrap();

    let transitions = sink.named_for("geniuslocus.estate.mount_state_transition", &handle);
    let mounted = transitions.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("state").map(|v| v.as_str()) == Some("mounted")
        } else { false }
    });
    assert!(mounted.is_some(), "open must emit a mounted transition");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// close emits an unmounted transition. Mirrors Swift
/// §2.test_closeEmitsUnmountedTransition.
#[test]
fn close_emits_unmounted_transition() {
    let _guard = global_lock();
    // Open with monitoring off so setup metrics don't mix with the close metric.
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
    Intellectus::set_enabled(true);
    let _ = coord.close(&handle);

    let transitions = sink.named_for("geniuslocus.estate.mount_state_transition", &handle);
    let unmounted = transitions.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("state").map(|v| v.as_str()) == Some("unmounted")
        } else { false }
    });
    assert!(unmounted.is_some(), "close must emit an unmounted transition");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

// MARK: - §4 Lifecycle

/// quiesce emits a quiesced transition. Mirrors Swift
/// §4.test_quiesceEmitsQuiescedTransition.
#[test]
fn quiesce_emits_quiesced_transition() {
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
    Intellectus::set_enabled(true);
    coord.quiesce(&handle).unwrap();

    let transitions = sink.named_for("geniuslocus.estate.mount_state_transition", &handle);
    let quiesced = transitions.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("state").map(|v| v.as_str()) == Some("quiesced")
        } else { false }
    });
    assert!(quiesced.is_some(), "quiesce must emit a quiesced transition");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// drain emits draining then quiesced transitions. Mirrors Swift
/// §4.test_drainEmitsDrainingThenQuiesced.
#[test]
fn drain_emits_draining_then_quiesced_transitions() {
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
    Intellectus::set_enabled(true);
    coord.drain(&handle).unwrap();

    let transitions = sink.named_for("geniuslocus.estate.mount_state_transition", &handle);
    let draining = transitions.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("state").map(|v| v.as_str()) == Some("draining")
        } else { false }
    });
    let quiesced = transitions.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("state").map(|v| v.as_str()) == Some("quiesced")
        } else { false }
    });
    assert!(draining.is_some(), "drain must emit a draining transition");
    assert!(quiesced.is_some(), "drain must emit a quiesced transition after draining");
    assert_eq!(transitions.len(), 2,
        "drain must emit exactly 2 mount-state transitions; got {}", transitions.len());

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
