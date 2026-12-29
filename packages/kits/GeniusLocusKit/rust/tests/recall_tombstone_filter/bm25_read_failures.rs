// codechi:test rit
use genius_locus_kit::composed_recall_operators::{ComposedRow, ComposedUnit, ScoreAggregate};
use genius_locus_kit::coordinator::VerbDispatchError;
use genius_locus_kit::verbs::lexicon::VerbError;
use genius_locus_kit::recall::GLKRecallMode;

use super::support::{NOW, request, capture_indexed, tombstoned_pair};
use super::failing_tombstones::{Fault, provision_glk_estate_with_failing_tombstones};

/// Assert the verb and the store-unavailable reason on a BM25 failure.
fn assert_bm25_store_failure<T: std::fmt::Debug>(result: Result<T, VerbDispatchError>, expected_verb: &str) {
    assert!(
        matches!(&result, Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, reason }))
            if verb == expected_verb && reason.contains("store unavailable:")),
        "expected {expected_verb} UnderlyingEstateFailure containing store unavailable, got {result:?}"
    );
}

/// Fail the first BM25 tombstone read and assert that recall returns the failure.
fn assert_bm25_recall_failure(mode: GLKRecallMode) {
    let (coord, handle, _storage, armed, _target, _twin) =
        tombstoned_pair("quokka burrow target row", "quokka burrow live twin row");
    // The unscoped lexical lane is the first tombstone read in each mode.
    armed.arm(Fault::Nth(1));
    let result = coord.recall_scored(&handle, request(mode, "quokka"), NOW + 1);
    let seen = armed.seen();
    armed.disarm();
    assert!(seen >= 1, "BM25 tombstone read must run: {mode:?}");
    assert_bm25_store_failure(result, "recall");
}

#[test]
fn bm25_tombstone_read_failure_fails_union_best_recall() {
    assert_bm25_recall_failure(GLKRecallMode::UnionBest);
}

#[test]
fn bm25_tombstone_read_failure_fails_hybrid_recall() {
    assert_bm25_recall_failure(GLKRecallMode::Hybrid);
}

#[test]
fn bm25_tombstone_read_failure_fails_corpus_only_recall() {
    assert_bm25_recall_failure(GLKRecallMode::CorpusOnly);
}

#[test]
fn bm25_tombstone_read_failure_fails_score_units_bm25() {
    let (coord, handle, _storage, armed, _target, twin) =
        tombstoned_pair("quokka burrow target row", "quokka burrow live twin row");
    let units = vec![ComposedUnit::new(vec![ComposedRow {
        id: twin,
        // ComposedRow.event_time is epoch seconds.
        event_time: NOW / 1000,
        wing: String::new(),
        room: String::new(),
    }])];
    armed.arm(Fault::Nth(1));
    let result = coord.score_units_bm25(&handle, &units, "quokka", ScoreAggregate::Max);
    let seen = armed.seen();
    armed.disarm();
    assert!(seen >= 1, "BM25 tombstone read must run");
    assert_bm25_store_failure(result, "scoreUnitsBM25");
}

/// Guard: a failed BM25 probe is skipped rather than failing the hunt.
#[test]
fn hunt_guard_bm25_tombstone_read_failure_skips_probe() {
    let (mut coord, handle, _storage, armed) = provision_glk_estate_with_failing_tombstones();
    capture_indexed(&mut coord, &handle, "quokka burrow target row");
    capture_indexed(&mut coord, &handle, "quokka burrow live twin row");
    // The probe filter is read 1. A model with no vector rows avoids lane 1,
    // so the sole probe's BM25 tombstone read is read 2.
    armed.arm(Fault::Nth(2));
    let result = coord.hunt_contradictions(&handle, "no-such-model", 1, None, 64, NOW);
    let seen = armed.seen();
    armed.disarm();
    let report = result.expect("hunt skips the failed BM25 probe");
    assert_eq!(report.probes_scanned, 1, "hunt must reach the corpus probe");
    assert_eq!(seen, 2, "the sole BM25 probe's tombstone read must fail");
    assert_eq!(report.pairs_screened, 0, "the failed probe contributes no candidate pairs");
}
