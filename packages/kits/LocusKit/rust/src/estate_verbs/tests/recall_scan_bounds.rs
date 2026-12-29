// codechi:test zit
use super::support::*;

#[test]
fn large_limit_returns_all_drawers_above_cap() {
    const N: usize = RECALL_CANDIDATE_CAP + 1;
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    // N is one past RECALL_CANDIDATE_CAP, so returning all N proves the large limit lifts the cap.
    capture_batch_n(&estate, N);

    let mut frame = unconfirmed_frame();
    frame.hydration_level = HydrationLevel::Structured;
    frame.limit = Some(10_000_000); // VaultBridge full-scan intent
    let rows = estate.recall(frame, 1_700_001_000).collect_all();
    assert_eq!(rows.len(), N, "limit 10_000_000 must return all {N}; got {}", rows.len());
}

#[test]
fn small_limit_stays_bounded_at_cap() {
    const N: usize = RECALL_CANDIDATE_CAP + 1;
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    capture_batch_n(&estate, N);

    let mut frame = unconfirmed_frame();
    frame.hydration_level = HydrationLevel::Structured;
    frame.limit = Some(20);
    let rows = estate.recall(frame, 1_700_001_000).collect_all();
    // Director-style callers keep the RECALL_CANDIDATE_CAP candidate floor;
    // they never get all N. The page size is the limit, but collect_all drains
    // every page up to scan_bound = max(20, RECALL_CANDIDATE_CAP).
    assert!(
        rows.len() <= RECALL_CANDIDATE_CAP,
        "limit 20 on {N}-drawer estate must not exceed cap {}; got {}",
        RECALL_CANDIDATE_CAP,
        rows.len()
    );
}

// The newest-first bounded scan keeps the NEWEST drawers under the cap.
//
// With N = RECALL_CANDIDATE_CAP + 1 drawers (doc-0 .. doc-{N-1}, timestamps
// 1_700_000_001 .. 1_700_000_001 + (N - 1), eventTime equal to filedAt) and a
// Director-style frame (limit = None → scan_bound = RECALL_CANDIDATE_CAP),
// the scan reads (eventTime DESC, content DESC, id DESC) and must retain the
// RECALL_CANDIDATE_CAP newest drawers (doc-1 .. doc-{N-1}), excluding doc-0.
// We verify that the newest doc-{N-1} appears and the oldest doc-0 does not.
#[test]
fn desc_bounded_scan_returns_newest_drawers_above_cap() {
    const N: usize = RECALL_CANDIDATE_CAP + 1;
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    // Insert N drawers in strictly-ascending eventTime order so the
    // oldest/newest distinction is unambiguous.
    capture_batch_n(&estate, N);

    // Director-style frame: no explicit limit → scan_bound = RECALL_CANDIDATE_CAP.
    let mut frame = unconfirmed_frame();
    frame.hydration_level = HydrationLevel::Full; // need content to identify drawer

    let rows = estate.recall(frame, 1_700_001_000).collect_all();

    // Exactly RECALL_CANDIDATE_CAP rows; not N (full estate) and not fewer.
    assert_eq!(
        rows.len(),
        RECALL_CANDIDATE_CAP,
        "{N}-drawer estate with no limit should yield {} rows; got {}",
        RECALL_CANDIDATE_CAP,
        rows.len(),
    );

    // The newest drawer (doc-{N-1}) must be in the cap window.
    let has_newest = rows.iter().any(|d| d.content == format!("doc-{}", N - 1));
    assert!(has_newest, "doc-{} (newest) must be within the {RECALL_CANDIDATE_CAP}-row cap", N - 1);

    // The oldest drawer ("doc-0") must have been excluded by the cap.
    let has_oldest = rows.iter().any(|d| d.content == "doc-0");
    assert!(!has_oldest, "doc-0 (oldest) must be excluded by the {RECALL_CANDIDATE_CAP}-row newest-first cap");
}
