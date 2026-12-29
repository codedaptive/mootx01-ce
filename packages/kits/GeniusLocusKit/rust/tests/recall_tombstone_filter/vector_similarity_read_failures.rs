// codechi:test rit
use std::sync::Arc;
use engram_lib::Engram;
use genius_locus_kit::VectorSimilaritySignal;
use persistence_kit::predicate::OrderClause;
use persistence_kit::types::TypedValue;

use super::support::{NOW, frame, plant_signal_drawers, signal_context, associate_pairs, diagnostics, has_live_pair};
use super::failing_tombstones::{Fault, provision_glk_estate_with_failing_tombstones};

/// The probe filter's tombstone read fails: the pass's only emission is one
/// "probe-source scan failed:" summary, with no Associate frame. The signal
/// does not name the recall stage `corpus.tombstones`.
#[test]
fn vector_similarity_probe_tombstone_read_failure_emits_one_failure_summary() {
    let (coord, handle, storage, fault) = provision_glk_estate_with_failing_tombstones();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let _ids = plant_signal_drawers(&coord, &handle, &storage);
    let index_state = coord.corpus_index_state_for(&handle);
    assert!(index_state.is_some(), "a GLK estate registers its CorpusKit index state");

    let spec = VectorSimilaritySignal::spec(
        Arc::clone(&store),
        "minilm-v6".to_string(),
        VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
        VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
        None,
        index_state,
        None,
    );
    fault.arm(Fault::Nth(1));
    let emissions = (spec.emit)(&signal_context());
    fault.disarm();

    assert!(associate_pairs(&emissions).is_empty(), "no Associate frame after a probe-read failure: {emissions:?}");
    let diags = diagnostics(&emissions);
    let summaries: Vec<_> = diags.iter().filter(|(t, _)| t == "vector_similarity.scan.summary").collect();
    assert_eq!(summaries.len(), 1, "exactly one scan summary: {diags:?}");
    assert!(summaries[0].1.starts_with("probe-source scan failed:"), "the summary reports the probe failure: {diags:?}");
    assert!(
        !diags.iter().any(|(t, d)| t.contains("corpus.tombstones") || d.contains("corpus.tombstones")),
        "no corpus.tombstones text: {diags:?}"
    );
    assert_eq!(emissions.len(), 1, "the summary is the only emission: {emissions:?}");
}

/// The neighbour filter's tombstone read fails (the second read: the probe
/// read passes, one probe, no corpus lane, so one neighbour read). The lane is
/// empty, silently: no Associate frame, no failure diagnostic, and the success
/// summary reports 0 candidate pairs.
#[test]
fn vector_similarity_neighbour_tombstone_read_failure_empties_lane_silently() {
    use persistence_kit::timestamp::{MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS};
    use persistence_kit::types::Column;

    let (coord, handle, storage, fault) = provision_glk_estate_with_failing_tombstones();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let ids = plant_signal_drawers(&coord, &handle, &storage);
    let probe = coord.capture(&handle, frame("signal planted newest", "tombstone-filter"), NOW).expect("capture").id;
    // After all captures, outrank the actual newest row across every model so
    // the live minilm-v6 drawer is the sole probe, regardless of other rows.
    let newest_rows = storage.row_store().query_projected(
        "vectors",
        &["item_id", "model_id", "filed_at"],
        None,
        &[OrderClause::descending(Column::new("vectors", "filed_at"))],
        Some(1),
        None,
    ).expect("newest vector row across all models");
    let newest = newest_rows.first().expect("captures planted vector rows");
    let Some(TypedValue::Timestamp(newest_filed_at)) = newest.get("filed_at") else {
        panic!("the newest vector row must have a Timestamp: {newest:?}");
    };
    let probe_filed_at = newest_filed_at.checked_add(1).expect("a timestamp after the newest vector row");
    assert!(
        (MIN_ROUND_TRIP_MS..=MAX_ROUND_TRIP_MS).contains(&probe_filed_at),
        "the probe timestamp must be supported: {probe_filed_at}; newest row: {newest:?}"
    );
    store.add_vector(&probe, &Engram::ZERO, "minilm-v6", "v1", probe_filed_at).expect("add_vector");
    assert_eq!(store.recent_item_ids(1).expect("recent_item_ids"), vec![probe.clone()], "precondition: the live drawer is the one probe");
    let index_state = coord.corpus_index_state_for(&handle);
    assert!(index_state.is_some(), "a GLK estate registers its CorpusKit index state");

    let spec = VectorSimilaritySignal::spec(
        Arc::clone(&store),
        "minilm-v6".to_string(),
        VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
        1,
        None,
        index_state,
        None,
    );
    fault.disarm();
    let healthy_emissions = (spec.emit)(&signal_context());
    assert!(
        has_live_pair(&associate_pairs(&healthy_emissions), &probe, &ids[1]),
        "precondition: the healthy lane emits the live probe/twin pair: {healthy_emissions:?}"
    );
    fault.arm(Fault::Nth(2));
    let emissions = (spec.emit)(&signal_context());
    let reads = fault.seen();
    fault.disarm();

    assert_eq!(reads, 2, "one probe read and one neighbour read");
    assert!(associate_pairs(&emissions).is_empty(), "the failed lane emits nothing: {emissions:?}");
    assert_eq!(emissions.len(), 1, "only the success summary: {emissions:?}");
    let diags = diagnostics(&emissions);
    assert_eq!(diags.len(), 1, "only the success summary: {diags:?}");
    assert_eq!(diags[0].0, "vector_similarity.scan.summary");
    assert!(!diags[0].1.contains("failed"), "no failure diagnostic: {diags:?}");
    assert!(
        diags[0].1.starts_with("5-minute proximity pass found 0 candidate pair(s), emitting 0;"),
        "the success summary reports 0 candidate pairs: {diags:?}"
    );
}
