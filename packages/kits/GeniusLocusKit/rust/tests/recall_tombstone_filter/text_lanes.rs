// codechi:test zit
use genius_locus_kit::recall::GLKRecallMode;

use super::support::{NOW, provision_glk_estate, frame, tombstone, recalled, capture_indexed};

// MARK: - Text lanes: bm25, Hamming, dense

/// A tombstoned drawer that matches `query` is absent from its recall, and its
/// live twin, which shares the query's token, is still recalled. The twin keeps
/// the post-tombstone assertion from passing on an empty recall.
///
/// The candidate filter in `recall_fetch::run` retains each text lane's list:
/// bm25, the Hamming and fingerprint lists, and dense. Each lane also filters
/// tombstones at its own read: CorpusKit's bm25 and dense reads, and
/// `LiveContentFilter::nearest` for Hamming. So the candidate filter is not the
/// only guard on a text lane.
fn text_lane_drops_tombstoned_drawer(query: &str, target_content: &str, twin_content: &str) {
    let (mut coord, handle, storage) = provision_glk_estate();
    let target = capture_indexed(&mut coord, &handle, target_content);
    let twin = capture_indexed(&mut coord, &handle, twin_content);

    let before = recalled(&coord, &handle, GLKRecallMode::UnionBest, query);
    assert!(before.contains(&target), "precondition: the query recalls the target before the tombstone: {before:?}");

    tombstone(&target, &storage);
    // A tombstone written straight to CorpusKit moves no recall generation, so a
    // filler capture forces a fresh fetch.
    coord.capture(&handle, frame("unrelated filler row", "tombstone-filter"), NOW).expect("capture filler");

    let after = recalled(&coord, &handle, GLKRecallMode::UnionBest, query);
    assert!(!after.contains(&target), "the tombstoned drawer is absent from the query's recall: {after:?}");
    assert!(after.contains(&twin), "the live twin is still recalled by the query: {after:?}");
}

/// bm25 lane: the query's only token sits in the target and the twin, so the
/// lexical lane ranks both. Its list is retained by the candidate filter in
/// `recall_fetch::run`.
#[test]
fn bm25_lane_drops_tombstoned_drawer() {
    text_lane_drops_tombstoned_drawer(
        "quokka",
        "quokka burrow target row",
        "quokka burrow live twin row",
    );
}

/// Hamming lane: the query is the target's full text, so the target is the
/// nearest fingerprint. Its list is retained by the candidate filter in
/// `recall_fetch::run`, and the fingerprint lane merges into that list before the
/// filter runs.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hamming_lane_drops_tombstoned_drawer() {
    text_lane_drops_tombstoned_drawer(
        "quokka burrow target row",
        "quokka burrow target row",
        "quokka burrow live twin row",
    );
}

/// Dense lane: the query is a shorter phrase of the target, so the dense
/// signals rank the target and its twin. Its list is retained by the candidate
/// filter in `recall_fetch::run`.
#[test]
fn dense_lane_drops_tombstoned_drawer() {
    text_lane_drops_tombstoned_drawer(
        "quokka burrow",
        "quokka burrow target row",
        "quokka burrow live twin row",
    );
}

/// Fingerprint lane (Lane B, the `distillation-features-v1` read in
/// `recall_scored_multi_lane`). The lane runs only when the query's structural
/// fingerprint is non-zero, and a lowercase query has a zero fingerprint, so
/// the lowercase text-lane queries above never reach it. This query is
/// capitalised, and the target's content equals it, so the target's
/// fingerprint matches the probe exactly. The live twin shares the query's
/// tokens and is recalled by the lexical lanes, which keeps the post-tombstone
/// assertion from passing on an empty recall.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn fingerprint_lane_drops_tombstoned_drawer() {
    let query = "Quokka Burrow Survey";
    let (mut coord, handle, storage) = provision_glk_estate();
    let target = capture_indexed(&mut coord, &handle, query);
    let twin = capture_indexed(&mut coord, &handle, "Quokka Burrow Survey Notes");
    let modes = [("CorpusOnly", GLKRecallMode::CorpusOnly), ("Hybrid", GLKRecallMode::Hybrid)];

    for (label, mode) in modes {
        let before = recalled(&coord, &handle, mode, query);
        assert!(before.contains(&target), "precondition, {label}: the query recalls the target before the tombstone: {before:?}");
    }

    tombstone(&target, &storage);
    // A tombstone written straight to CorpusKit moves no recall generation, so a
    // filler capture forces a fresh fetch.
    coord.capture(&handle, frame("unrelated filler row", "tombstone-filter"), NOW).expect("capture filler");

    let mut failures = Vec::new();
    for (label, mode) in modes {
        let after = recalled(&coord, &handle, mode, query);
        if after.contains(&target) {
            failures.push(format!("{label}: the tombstoned drawer came back: {after:?}"));
        }
        if !after.contains(&twin) {
            failures.push(format!("{label}: the live twin is missing: {after:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
