use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use intellectus_lib::{Intellectus, NoOpSink, StatSample};

use super::support::{global_lock, locus_only_params, make_stores, test_owner, CapturingSink};

// MARK: - §3 Provision

/// provision emits a provision metric with the correct kind tag. Mirrors Swift
/// §3.test_provisionEmitsProvisionMetricWithKindTag.
#[test]
fn provision_emits_provision_metric_with_kind_tag_locus_only() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord.provision(
        new_database, store, storage, None,
        test_owner(),
        locus_only_params("test"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();

    let provision_metrics = sink.named_for("geniuslocus.estate.provision", &handle);
    assert_eq!(provision_metrics.len(), 1,
        "provision must emit exactly 1 provision metric; got {}", provision_metrics.len());

    if let Some(StatSample::Metric { tags, .. }) = provision_metrics.first() {
        assert_eq!(tags.get("kind").map(|v| v.as_str()), Some("LocusOnly"),
            "kind tag must be 'LocusOnly'; got {:?}", tags.get("kind"));
    } else {
        panic!("no provision metric emitted");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// Two provision calls emit two provision metrics. Mirrors Swift
/// §3.test_twoProvisionCallsEmitTwoMetrics.
#[test]
fn two_provision_calls_emit_two_metrics() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let (token1, store1, storage1) = make_stores();
    let (token2, store2, storage2) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle1 = coord.provision(
        token1, store1, storage1, None,
        test_owner(),
        locus_only_params("estate-1"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    let handle2 = coord.provision(
        token2, store2, storage2, None,
        test_owner(),
        locus_only_params("estate-2"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();

    // One provision metric per estate, two in all.
    for handle in [&handle1, &handle2] {
        assert_eq!(sink.named_for("geniuslocus.estate.provision", handle).len(), 1,
            "each of the two provision calls must emit exactly 1 provision metric for its estate");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

// MARK: - §5 Noun count

/// open emits noun_count=0 for a fresh estate. Mirrors Swift
/// §5.test_openEmitsNounCountZeroForFreshEstate.
#[test]
fn open_emits_noun_count_zero_for_fresh_estate() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let (_new_database, store, _storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, test_owner(), 1, 10).unwrap();

    let noun_count_metrics = sink.named_for("geniuslocus.estate.noun_count", &handle);
    assert_eq!(noun_count_metrics.len(), 1,
        "open must emit exactly 1 noun_count metric; got {}", noun_count_metrics.len());

    if let Some(StatSample::Metric { value, tags, .. }) = noun_count_metrics.first() {
        assert_eq!(*value, 0.0,
            "noun_count must be 0.0 for a fresh estate; got {value}");
        assert!(tags.contains_key("estate_id"),
            "noun_count metric must carry an estate_id tag");
    } else {
        panic!("no noun_count metric emitted");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
