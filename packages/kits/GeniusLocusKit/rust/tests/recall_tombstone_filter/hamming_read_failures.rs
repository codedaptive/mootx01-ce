// codechi:test rit
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{NOW, request, tombstoned_target_with_live_twin, tombstoned_pair};
use super::failing_tombstones::Fault;

/// A union-best recall of `query` whose scope is exactly `ids` (`Filter::IdIn`).
/// The frame scan takes the scope's tombstoned members out, and the named scope
/// is what `binary_lane_nearest` ranks when it is scoped.
fn scoped_request(ids: &[String], query: &str) -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed, Filter::IdIn(ids.to_vec())]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_query_text(query.to_string())
    .with_frontier_k(64)
}

/// Failure rule on the Hamming lane of a union-best recall. `LiveContentFilter::nearest`
/// runs the Hamming read at ordinal 2 (bm25 is 1, dense is 3, the pool is 4). When
/// that read fails, the lane is empty and the recall names `corpus.tombstones`.
/// The pool read at ordinal 4 still filters the target, so the target is absent
/// either way: the stage is what this gate pins. A filter that swallows the
/// Hamming read's error serves the lane with no stage named.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn union_hamming_read_failure_names_stage() {
    let (coord, handle, _storage, armed, target, _twin) = tombstoned_target_with_live_twin();

    armed.arm(Fault::Nth(2));
    let failed = coord.recall_scored(&handle, request(GLKRecallMode::UnionBest, "quokka"), NOW + 1);
    let seen = armed.seen();
    armed.disarm();
    let failed = failed.expect("the union recall is Ok when the Hamming tombstone read fails");

    assert!(seen >= 2, "the Hamming read (ordinal 2) ran: seen={seen}");
    assert!(
        failed.hits.iter().all(|h| h.id != target),
        "no tombstoned id is served on a failed Hamming read: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed Hamming read names the stage: {:?}",
        failed.degraded_stages
    );
}

/// Failure rule on the scoped Hamming read (`binary_lane_nearest`, scoped branch).
/// The scope is an `IdIn` filter, so the frame scan already takes the tombstoned
/// target out, and the lane's scope is the live twin alone. The scoped lane's
/// tombstone check is the third read of this shape: the frame scan is the first,
/// and the lexical read is the second. When that check fails, the lane is empty
/// and the recall names `corpus.tombstones`.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn scoped_hamming_read_failure_names_stage() {
    let (coord, handle, _storage, armed, target, twin) =
        tombstoned_pair("quokka burrow target row", "quokka burrow live twin row");

    armed.arm(Fault::Nth(3));
    let failed = coord.recall_scored(&handle, scoped_request(&[target.clone(), twin.clone()], "quokka"), NOW + 1);
    let seen = armed.seen();
    armed.disarm();
    let failed = failed.expect("the scoped recall is Ok when the Hamming tombstone check fails");
    assert!(seen >= 3, "the scoped Hamming check (ordinal 3) ran: seen={seen}");

    assert!(
        failed.hits.iter().all(|h| h.id != target),
        "no tombstoned id is served on a failed scoped Hamming read: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed stage is named: {:?}",
        failed.degraded_stages
    );
}

/// Failure rule on the Hamming lane of a multi-lane recall. `Hybrid` runs its
/// Hamming read at ordinal 2 (ordinal 1 is bm25), inside `LiveContentFilter::nearest`.
/// A failed read empties that lane. The fingerprint read at ordinal 3 still runs
/// and filters the target, so the target is absent only if the Hamming lane stays
/// empty. A filter that swallows the Hamming read's error lets the target through
/// this lane, and the gate fails on that.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hamming_read_failure_serves_no_tombstoned_id() {
    let (coord, handle, _storage, armed, target, _twin) =
        tombstoned_pair("Quokka Burrow Survey", "Quokka Burrow Survey Notes");

    armed.arm(Fault::Nth(2));
    let failed = coord.recall_scored(&handle, request(GLKRecallMode::Hybrid, "Quokka Burrow Survey"), NOW + 1);
    let seen = armed.seen();
    armed.disarm();
    let failed = failed.expect("the hybrid recall is Ok when the Hamming tombstone read fails");
    assert!(seen >= 2, "the Hamming lane's read (ordinal 2) ran: seen={seen}");

    assert!(
        failed.hits.iter().all(|h| h.id != target),
        "no tombstoned id is served on a failed Hamming read: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
}

/// Failure rule on the fingerprint lane of a multi-lane recall (Lane B of
/// `recall_scored_multi_lane`), in the two modes whose query path runs it:
/// `CorpusOnly` and `Hybrid`. Both modes issue the same three tombstone reads in
/// this shape: BM25 (ordinal 1), Lane A's Hamming read (ordinal 2), then Lane B's
/// fingerprint read (ordinal 3). Only ordinal 3 fails here, so Lane A's read
/// succeeds. When Lane B's read fails, Lane B stays empty and names
/// `corpus.tombstones`, and the recall is Ok and serves no tombstoned id.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn fingerprint_lane_read_failure_names_stage_and_serves_no_tombstoned_id() {
    for mode in [GLKRecallMode::CorpusOnly, GLKRecallMode::Hybrid] {
        let (coord, handle, _storage, armed, target, _twin) =
            tombstoned_pair("Quokka Burrow Survey", "Quokka Burrow Survey Notes");

        armed.arm(Fault::Nth(3));
        let failed = coord.recall_scored(&handle, request(mode, "Quokka Burrow Survey"), NOW + 1);
        let seen = armed.seen();
        armed.disarm();
        let failed = failed.unwrap_or_else(|e| {
            panic!("{mode:?}: the recall is Ok when the fingerprint tombstone read fails: {e:?}")
        });
        assert!(seen >= 3, "{mode:?}: the fingerprint lane's read (ordinal 3) ran: seen={seen}");

        assert!(
            failed.hits.iter().all(|h| h.id != target),
            "{mode:?}: no tombstoned id is served on a failed fingerprint read: {:?}",
            failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
        );
        assert!(
            failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
            "{mode:?}: the failed fingerprint lane names the stage: {:?}",
            failed.degraded_stages
        );
    }
}
