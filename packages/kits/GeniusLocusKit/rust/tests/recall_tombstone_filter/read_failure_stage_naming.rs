// codechi:test rit
use genius_locus_kit::recall::GLKRecallMode;

use super::support::{NOW, frame, tombstone, request, browse_request, capture_indexed, tombstoned_target_with_live_twin};
use super::failing_tombstones::{Fault, provision_glk_estate_with_failing_tombstones};

/// Failure rule, part 1 (`recall_fetch.rs` `note_tombstone_failure`,
/// GENIUSLOCUSKIT_SPEC "Failure rule"): when GLK's tombstone filter fails,
/// recall is Ok, serves no tombstoned id, and names `corpus.tombstones`.
/// The BM25 read (ordinal 1) succeeds; its failure would fail the verb. The
/// Hamming read (ordinal 2) fails and names the degraded stage.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn tombstone_read_failure_serves_no_tombstoned_id_and_names_stage() {
    let (coord, handle, _storage, armed, target, _twin) = tombstoned_target_with_live_twin();

    armed.arm(Fault::AllExcept(1));
    let failed = coord.recall_scored(&handle, request(GLKRecallMode::UnionBest, "quokka"), NOW + 1);
    armed.disarm();
    let failed = failed.expect("the recall is Ok when the tombstone read fails");

    assert!(
        failed.hits.iter().all(|h| h.id != target),
        "no tombstoned id is served on a failed tombstone read: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed stage is named: {:?}",
        failed.degraded_stages
    );
}

/// Failure rule on the locus-only lanes (`recall_scored_locus_only`, reached by
/// LocusOnly and NodeTreeNative). The frame scan's tombstone read fails, so the
/// lane empties: the recall is Ok, serves no tombstoned id, and names
/// `corpus.tombstones`. The locus lane keeps no fetch cache, so nothing holds the
/// failed result either.
#[test]
fn locus_only_tombstone_read_failure_names_stage_and_serves_no_tombstoned_id() {
    let (mut coord, handle, storage, armed) = provision_glk_estate_with_failing_tombstones();
    let target = capture_indexed(&mut coord, &handle, "quokka burrow target row");

    let before = coord
        .recall_scored(&handle, request(GLKRecallMode::LocusOnly, "quokka"), NOW + 1)
        .expect("recall before the tombstone");
    assert!(before.hits.iter().any(|h| h.id == target), "precondition: the target is recalled before the tombstone");

    tombstone(&target, &storage);
    // As in `tombstoned_target_with_live_twin`: a filler capture makes the next
    // recall read afresh instead of serving what the recall above saw.
    coord.capture(&handle, frame("unrelated filler row", "tombstone-filter"), NOW).expect("capture filler");

    armed.arm(Fault::All);
    let failed = coord.recall_scored(&handle, request(GLKRecallMode::LocusOnly, "quokka"), NOW + 1);
    armed.disarm();
    let failed = failed.expect("the locus-only recall is Ok when the tombstone read fails");

    assert!(
        failed.hits.iter().all(|h| h.id != target),
        "no tombstoned id is served on a failed tombstone read: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed stage is named: {:?}",
        failed.degraded_stages
    );
}

/// Failure rule on a browse (no question). A browse with no tunnels reads
/// tombstones twice: the frame scan (ordinal 1) and the candidate filter (ordinal
/// 2). Under `Fault::All` the scan admits no row, and the browse is Ok, serves no
/// tombstoned id, and names `corpus.tombstones`.
#[test]
fn browse_tombstone_read_failure_names_stage_and_serves_no_tombstoned_id() {
    let (mut coord, handle, storage, armed) = provision_glk_estate_with_failing_tombstones();
    let target = capture_indexed(&mut coord, &handle, "quokka burrow target row");

    let before = coord
        .recall_scored(&handle, browse_request(50, 64), NOW + 1)
        .expect("browse before the tombstone");
    assert!(before.hits.iter().any(|h| h.id == target), "precondition: the target is in the browse before the tombstone");

    tombstone(&target, &storage);
    coord.capture(&handle, frame("unrelated filler row", "tombstone-filter"), NOW).expect("capture filler");

    armed.arm(Fault::All);
    let failed = coord.recall_scored(&handle, browse_request(50, 64), NOW + 1);
    armed.disarm();
    let failed = failed.expect("the browse is Ok when the tombstone read fails");

    assert!(
        failed.hits.iter().all(|h| h.id != target),
        "no tombstoned id is served on a failed browse tombstone read: {:?}",
        failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
    );
    assert!(
        failed.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
        "the failed stage is named on a browse: {:?}",
        failed.degraded_stages
    );
}

/// Failure rule, part 2: a failed tombstone read sets `transient_failure`
/// (`note_tombstone_failure` in `recall_fetch.rs`), and `recall_union_best` stores
/// a fetch only when it is not transient. The result is internal to
/// `RecallFetched`, not public, so the observable effect is the next recall: it
/// reads afresh and recalls the live twin. A cached failure would serve the empty
/// result again.
#[test]
fn failed_tombstone_read_is_not_cached() {
    let (coord, handle, _storage, armed, target, twin) = tombstoned_target_with_live_twin();

    armed.arm(Fault::AllExcept(1));
    let failed = coord.recall_scored(&handle, request(GLKRecallMode::UnionBest, "quokka"), NOW + 1);
    armed.disarm();
    failed.expect("the recall is Ok when the tombstone read fails");

    let next = coord
        .recall_scored(&handle, request(GLKRecallMode::UnionBest, "quokka"), NOW + 1)
        .expect("recall after the failure");
    assert!(
        next.hits.iter().any(|h| h.id == twin),
        "the failed fetch was not cached: the next recall reads afresh and recalls the live twin"
    );
    assert!(next.hits.iter().all(|h| h.id != target), "the tombstoned id stays absent after the failure");
    assert!(next.degraded_stages.is_empty(), "the next recall is clean: {:?}", next.degraded_stages);
}
