// codechi:test rit
use genius_locus_kit::recall::GLKRecallMode;

use super::support::{NOW, provision_glk_estate, request, capture_indexed, tombstoned_pair};
use super::failing_tombstones::Fault;

/// Failure rule on the Hamming lane (Lane A) of a multi-lane recall, in the two
/// modes whose query path runs it: `CorpusOnly` and `Hybrid`. All GLK filter
/// reads fail, as in Swift's `queryPathTombstoneReadFailureNamesTombstoneStage`;
/// the BM25 read succeeds because its failure would fail the verb. Lane A's failed read names
/// `corpus.tombstones`, not `vectorHamming.findNearest`. Lane B's failed read
/// names the same stage, so the stage appears exactly once, and no tombstoned id
/// is served.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hamming_lane_tombstone_read_failure_names_tombstone_stage_not_vector_stage() {
    for mode in [GLKRecallMode::CorpusOnly, GLKRecallMode::Hybrid] {
        let (coord, handle, _storage, armed, target, _twin) =
            tombstoned_pair("Quokka Burrow Survey", "Quokka Burrow Survey Notes");

        armed.arm(Fault::AllExcept(1));
        let failed = coord.recall_scored(&handle, request(mode, "Quokka Burrow Survey"), NOW + 1);
        let seen = armed.seen();
        armed.disarm();
        let failed = failed
            .unwrap_or_else(|e| panic!("{mode:?}: the recall is Ok when the tombstone read fails: {e:?}"));
        assert!(seen >= 1, "{mode:?}: a tombstone read ran: seen={seen}");

        assert!(
            !failed.degraded_stages.iter().any(|s| s == "vectorHamming.findNearest"),
            "{mode:?}: a failed tombstone read is not named as a vector failure: {:?}",
            failed.degraded_stages
        );
        let named = failed.degraded_stages.iter().filter(|s| *s == "corpus.tombstones").count();
        assert_eq!(
            named, 1,
            "{mode:?}: corpus.tombstones is named exactly once: {:?}",
            failed.degraded_stages
        );
        assert!(
            failed.hits.iter().all(|h| h.id != target),
            "{mode:?}: no tombstoned id is served on a failed tombstone read: {:?}",
            failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
        );
    }
}

/// Failure rule on Lane A (the Hamming lane) of a multi-lane recall with Lane B's
/// read left intact, in `CorpusOnly` and `Hybrid`. Both modes issue three tombstone
/// reads in this shape: BM25 (ordinal 1), Lane A's Hamming read (ordinal 2), then
/// Lane B's fingerprint read (ordinal 3). The BM25 read succeeds; a failure
/// there would fail the verb. Only ordinal 2 fails here, so `corpus.tombstones`
/// can only come from Lane A's tombstone arm in `recall_scored_multi_lane`. The
/// recall is Ok, the stage is named exactly once, the vector stage is not named,
/// and no tombstoned id is served.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn lane_a_only_tombstone_read_failure_names_stage_once() {
    for mode in [GLKRecallMode::CorpusOnly, GLKRecallMode::Hybrid] {
        let (coord, handle, _storage, armed, target, _twin) =
            tombstoned_pair("Quokka Burrow Survey", "Quokka Burrow Survey Notes");

        armed.arm(Fault::Nth(2));
        let failed = coord.recall_scored(&handle, request(mode, "Quokka Burrow Survey"), NOW + 1);
        let seen = armed.seen();
        armed.disarm();
        let failed = failed.unwrap_or_else(|e| {
            panic!("{mode:?}: the recall is Ok when Lane A's tombstone read fails: {e:?}")
        });
        assert!(seen >= 2, "{mode:?}: Lane A's read (ordinal 2) ran: seen={seen}");

        assert!(
            !failed.degraded_stages.iter().any(|s| s == "vectorHamming.findNearest"),
            "{mode:?}: a failed tombstone read is not named as a vector failure: {:?}",
            failed.degraded_stages
        );
        let named = failed.degraded_stages.iter().filter(|s| *s == "corpus.tombstones").count();
        assert_eq!(
            named, 1,
            "{mode:?}: corpus.tombstones is named exactly once: {:?}",
            failed.degraded_stages
        );
        assert!(
            failed.hits.iter().all(|h| h.id != target),
            "{mode:?}: no tombstoned id is served on a failed Lane A read: {:?}",
            failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>()
        );
    }
}

/// Control for the Hamming-lane gate above. A Hamming store failure with no
/// tombstone fault is named `vectorHamming.findNearest` and does not name
/// `corpus.tombstones`, in both modes. The gate's absence check on
/// `vectorHamming.findNearest` only means something while the store-failure arm
/// still names that stage. The seam is `inject_vector_hamming_error`, the same
/// test seam the parity gate `e1_forced_vector_hamming_failure_degrades_stage_and_query_survives`
/// uses.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn vector_hamming_failure_without_tombstone_fault_is_named_as_vector_stage() {
    for mode in [GLKRecallMode::CorpusOnly, GLKRecallMode::Hybrid] {
        let (mut coord, handle, _storage) = provision_glk_estate();
        capture_indexed(&mut coord, &handle, "quokka burrow kept row");
        coord.inject_vector_hamming_error("test: simulated find_nearest failure");

        let result = coord
            .recall_scored(&handle, request(mode, "quokka"), NOW + 1)
            .unwrap_or_else(|e| panic!("{mode:?}: the recall is Ok when the Hamming read fails: {e:?}"));
        assert!(
            result.degraded_stages.iter().any(|s| s == "vectorHamming.findNearest"),
            "{mode:?}: a non-tombstone Hamming failure is named as the vector stage: {:?}",
            result.degraded_stages
        );
        assert!(
            !result.degraded_stages.iter().any(|s| s == "corpus.tombstones"),
            "{mode:?}: no tombstone read failed, so the tombstone stage is not named: {:?}",
            result.degraded_stages
        );
    }
}
