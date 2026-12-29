// codechi:test zit
use super::support::*;

#[test]
fn structured_recall_returns_empty_content() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    capture_n(&estate, 5);

    // .structured with no content predicate → no-blob projected scan →
    // content == "" (spec § 7.3).
    let mut frame = unconfirmed_frame();
    frame.hydration_level = HydrationLevel::Structured;
    let rows = estate.recall(frame, 1_700_001_000).collect_all();
    assert_eq!(rows.len(), 5);
    for r in &rows {
        assert_eq!(r.content, "", "structured recall must return content == \"\"");
    }
}

#[test]
fn full_recall_returns_real_content() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    capture_n(&estate, 5);

    // .full → blob-loading scan → real content bodies.
    let mut frame = unconfirmed_frame();
    frame.hydration_level = HydrationLevel::Full;
    let rows = estate.recall(frame, 1_700_001_000).collect_all();
    assert_eq!(rows.len(), 5);
    for r in &rows {
        assert!(
            r.content.starts_with("doc-"),
            "full recall must return real content; got {:?}",
            r.content
        );
    }
}

#[test]
fn get_drawers_returns_rows_in_id_order_with_repeats_and_skips_absent() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    let a = estate.capture(CaptureFrame::new("first", CaptureChannel::Typed, "r",
        LatticeAnchor::udc("5"), "alice", "v1"), 1_700_000_001).unwrap();
    let b = estate.capture(CaptureFrame::new("second", CaptureChannel::Typed, "r",
        LatticeAnchor::udc("5"), "alice", "v1"), 1_700_000_002).unwrap();
    // The batched store read answers each id at most once; the estate
    // keeps the caller's order and repeats, and skips an absent id.
    let rows = estate.get_drawers(&[b.id.as_str(), "absent", a.id.as_str(), b.id.as_str()]).unwrap();
    let ids: Vec<&str> = rows.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, vec![b.id.as_str(), a.id.as_str(), b.id.as_str()]);
    assert_eq!(rows[1].content, "first");
    let distinct = estate.store.get_drawers(&[a.id.as_str(), a.id.as_str(), b.id.as_str()]).unwrap();
    assert_eq!(distinct.len(), 2, "the store answers each id once");
}

#[test]
fn get_drawers_matching_frame_drops_withdrawn_under_default_admits_under_override() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    let active = estate
        .capture(
            CaptureFrame::new("active one", CaptureChannel::Typed, "r",
                LatticeAnchor::udc("5"), "alice", "v1"),
            1_700_000_001,
        )
        .unwrap();
    let gone = estate
        .capture(
            CaptureFrame::new("withdrawn one", CaptureChannel::Typed, "r",
                LatticeAnchor::udc("5"), "alice", "v1"),
            1_700_000_002,
        )
        .unwrap();
    estate.withdraw(&gone.id, Some("test"), 1_700_000_003).unwrap();

    let ids = vec![active.id.clone(), gone.id.clone()];

    // Default frame (CurrentlyBelieve) → only the active drawer is admissible;
    // both rows physically load.
    let def = estate
        .get_drawers_matching_frame(
            &ids,
            &RecallFrame::new(vec![Filter::CurrentlyBelieve, Filter::Unconfirmed]),
        )
        .unwrap();
    let mut loaded: Vec<&String> = def.loaded_ids.iter().collect();
    loaded.sort();
    let mut expect_loaded = vec![&active.id, &gone.id];
    expect_loaded.sort();
    assert_eq!(loaded, expect_loaded, "both rows must load regardless of frame filter");
    assert_eq!(
        def.admissible.iter().map(|d| d.id.clone()).collect::<Vec<_>>(),
        vec![active.id.clone()],
        "default frame must admit only the active drawer"
    );

    // UsedToBelieve override → the withdrawn (Cluster B) drawer is admitted and
    // the active (Cluster A) one excluded — proving the filter is the frame's.
    let over = estate
        .get_drawers_matching_frame(
            &ids,
            &RecallFrame::new(vec![Filter::UsedToBelieve, Filter::Unconfirmed]),
        )
        .unwrap();
    assert_eq!(
        over.admissible.iter().map(|d| d.id.clone()).collect::<Vec<_>>(),
        vec![gone.id.clone()],
        "a UsedToBelieve frame must admit the withdrawn drawer and exclude the active one"
    );
    assert_eq!(over.admissible[0].state(), State::Withdrawn);

    // A non-existent id is absent from loaded_ids → caller degrades (keeps), not drops.
    let ghost = uuid::Uuid::new_v4().to_string();
    let res = estate
        .get_drawers_matching_frame(
            &[active.id.clone(), ghost.clone()],
            &RecallFrame::new(vec![Filter::CurrentlyBelieve, Filter::Unconfirmed]),
        )
        .unwrap();
    assert!(!res.loaded_ids.contains(&ghost), "non-existent id must be absent from loaded_ids");
    assert_eq!(res.loaded_ids.len(), 1);
    assert_eq!(
        res.admissible.iter().map(|d| d.id.clone()).collect::<Vec<_>>(),
        vec![active.id.clone()]
    );
}

#[test]
fn content_predicate_chain_still_filters() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    capture_n(&estate, 5); // doc-0 .. doc-4

    // A content-predicate chain forces the blob-loading scan so the
    // substring match runs — even at .structured hydration the match works.
    let frame = RecallFrame::new(vec![
        Filter::CurrentlyBelieve,
        Filter::Unconfirmed,
        Filter::ContentMatches("doc-3".to_string()),
    ]);
    let rows = estate.recall(frame, 1_700_001_000).collect_all();
    assert_eq!(rows.len(), 1, "exactly one drawer matches 'doc-3'");
    assert_eq!(rows[0].content, "doc-3");
}

// The ContentMatches predicate in get_drawers_matching_frame must see real
// content: BitmapOnly stripping happens only after evaluation.
#[test]
fn get_drawers_matching_frame_content_predicate_sees_real_content() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);

    // Capture two drawers with distinct content bodies.
    let d_alpha = estate
        .capture(
            CaptureFrame::new("needle text", CaptureChannel::Typed, "r",
                LatticeAnchor::udc("5"), "bilby", "v1"),
            1_700_000_001,
        )
        .unwrap();
    let _d_other = estate
        .capture(
            CaptureFrame::new("haystack", CaptureChannel::Typed, "r",
                LatticeAnchor::udc("5"), "bilby", "v1"),
            1_700_000_002,
        )
        .unwrap();

    // Query both IDs with a ContentMatches predicate at BitmapOnly hydration.
    // Evaluate must see the real body (not "") so "needle" matches;
    // then the content is stripped AFTER evaluation for the BitmapOnly result.
    let ids = vec![d_alpha.id.clone(), _d_other.id.clone()];
    let mut frame = RecallFrame::new(vec![
        Filter::CurrentlyBelieve,
        Filter::Unconfirmed,
        Filter::ContentMatches("needle".to_string()),
    ]);
    frame.hydration_level = HydrationLevel::BitmapOnly;

    let result = estate.get_drawers_matching_frame(&ids, &frame).unwrap();

    // Only "needle text" matches the predicate.
    assert_eq!(
        result.admissible.len(), 1,
        "P6-secfix: only the drawer containing 'needle' must be admissible; got {}",
        result.admissible.len()
    );
    assert_eq!(result.admissible[0].id, d_alpha.id,
        "P6-secfix: the admissible drawer must be d_alpha");
    // BitmapOnly stripping must still apply to the result (content == "").
    assert_eq!(result.admissible[0].content, "",
        "P6-secfix: BitmapOnly hydration must strip content AFTER predicate eval");
}
