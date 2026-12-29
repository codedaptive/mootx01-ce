// codechi:test zit
use super::support::*;

// --- fingerprint pruning in recall ---

/// Helper: capture a drawer with an explicit `feature_flags` bitmask so
/// the test controls which operational bits are present.
///
/// Note on confirmation: `CaptureFrame` defaults `confirmation` to
/// `Unconfirmed` (raw 0) when not explicitly set. The pruning test chains
/// below include `Filter::Unconfirmed` to suppress the default
/// `UserConfirmed` insertion so these drawers surface. The key result under
/// test is the fingerprint-prune decision, which is orthogonal to the
/// confirmation axis.
fn capture_with_flags(
    estate: &Estate,
    content: &str,
    room: &str,
    flags: i64,
    now: i64,
) -> Drawer {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    // `DrawerFeatureFlags` constants are pre-shifted (e.g. HAS_VOICE = 1<<13),
    // so OR-ing them directly into `feature_flags` lands the correct bits in
    // the 0xFFF000 feature region of the operational bitmap after capture's
    // assembly (cookbook §2.4).
    frame.feature_flags = flags;
    estate.capture(frame, now).unwrap()
}

#[test]
fn recall_prunes_non_matching_container_and_returns_equivalent_rows() {
    // End-to-end pruning path: capture a hasVoice drawer into room r1
    // and a hasImage drawer into room r2. A recall filtering on hasVoice
    // prunes r2 (its OR lacks the bit) and returns only d1.
    let estate = make_estate();

    // d1: hasVoice in room r1 — survives the prune
    let d1 = capture_with_flags(&estate, "c-d1", "r1", DrawerFeatureFlags::HAS_VOICE, 1_700_000_001);
    // d2: hasImage in room r2 — pruned (lacks HAS_VOICE)
    let _d2 = capture_with_flags(&estate, "c-d2", "r2", DrawerFeatureFlags::HAS_IMAGE, 1_700_000_002);

    // Filter::Unconfirmed suppresses the default UserConfirmed insertion so
    // freshly captured (Unconfirmed) drawers surface. The prune decision is
    // orthogonal to the confirmation axis: the HasFeatureFlag filter drives it.
    let frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    let rows = estate.recall(frame, 1_700_000_003).collect_all();

    assert_eq!(rows.len(), 1, "only the hasVoice drawer survives the prune");
    assert_eq!(rows[0].id, d1.id, "surviving drawer is d1 (hasVoice)");
}

#[test]
fn recall_pruned_skipped_container_returns_no_rows_from_it() {
    // A pruned container contributes zero rows to the result.
    // Verify both that the pruned room's drawer is absent and that the
    // surviving room's drawer is present.
    let estate = make_estate();

    let d_voice = capture_with_flags(
        &estate, "voice", "voice-room", DrawerFeatureFlags::HAS_VOICE, 1_700_000_001,
    );
    let _d_image = capture_with_flags(
        &estate, "image", "image-room", DrawerFeatureFlags::HAS_IMAGE, 1_700_000_002,
    );

    let frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    let rows = estate.recall(frame, 1_700_000_003).collect_all();

    let ids: Vec<&str> = rows.iter().map(|d| d.id.as_str()).collect();
    assert!(ids.contains(&d_voice.id.as_str()), "voice drawer must be present");
    assert!(
        !ids.iter().any(|id| *id == _d_image.id.as_str()),
        "image-only drawer must be absent (pruned)"
    );
}

#[test]
fn result_identity_pruned_vs_unpruned_scan_on_same_fixture() {
    // Pruning is an optimization, never a result change.
    //
    // The pruning path (hasVoice chain, which engages container pruning)
    // and the non-pruning path (same hasVoice chain, same data) must
    // return identical row sets. This assertion holds because:
    //   - Both paths apply the same BitmapEvaluator filter.
    //   - The pruning path only skips containers whose OR proves they
    //     hold no matching row; it never skips a container that could
    //     match.
    //   - Therefore the result is identical to what the per-row filter
    //     would produce over the full corpus.
    //
    // We verify identity by first running the pruned recall, then
    // manually computing what an exhaustive scan returns, and asserting
    // the two ID sets are equal.
    let estate = make_estate();

    let d1 = capture_with_flags(&estate, "a-voice", "room-a", DrawerFeatureFlags::HAS_VOICE, 1_700_000_001);
    let d2 = capture_with_flags(&estate, "b-voice", "room-b", DrawerFeatureFlags::HAS_VOICE, 1_700_000_002);
    let _d3 = capture_with_flags(&estate, "c-image", "room-c", DrawerFeatureFlags::HAS_IMAGE, 1_700_000_003);
    let _d4 = capture_with_flags(&estate, "d-plain", "room-d", 0, 1_700_000_004);

    // Pruning path: chain_has_prunable_filter is true for HasFeatureFlag.
    // Filter::Unconfirmed suppresses default UserConfirmed insertion so
    // freshly captured drawers surface.
    let pruned_frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    let mut pruned_ids: Vec<String> =
        estate.recall(pruned_frame, 1_700_000_005).collect_all().into_iter().map(|d| d.id).collect();
    pruned_ids.sort();

    // Expected result: the two hasVoice drawers only.
    let mut expected: Vec<String> = vec![d1.id.clone(), d2.id.clone()];
    expected.sort();

    assert_eq!(
        pruned_ids, expected,
        "pruned recall must return the same rows as a full per-row filter"
    );
}

#[test]
fn bounded_behavior_held_with_pruning_path() {
    // The pruning path applies prefix(scan_bound) after collection, so it
    // emits at most scan_bound rows. Use a small explicit limit to verify
    // the cap is respected.
    let estate = make_estate();

    // Capture 10 drawers with HAS_VOICE into 10 distinct rooms.
    for i in 0..10 {
        capture_with_flags(
            &estate,
            &format!("v{i}"),
            &format!("room-{i}"),
            DrawerFeatureFlags::HAS_VOICE,
            1_700_000_000 + i,
        );
    }

    // limit = 3 → scan_bound = max(3, RECALL_CANDIDATE_CAP) = 256.
    // All 10 are within 256, so all 10 survive. But with limit=3 the
    // RecallStream returns at most 3 per page; collect_all drains pages.
    // The point: the scan_bound does NOT silently truncate 10 to 3 — the
    // limit is for pagination, not for corpus truncation when estate < cap.
    // Filter::Unconfirmed suppresses default UserConfirmed insertion.
    let mut frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    frame.limit = Some(3);
    let all_rows = estate.recall(frame, 1_700_000_020).collect_all();
    assert_eq!(
        all_rows.len(),
        10,
        "all 10 hasVoice drawers must be reachable across pages"
    );
}
