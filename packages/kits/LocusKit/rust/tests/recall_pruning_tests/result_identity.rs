// codechi:test zit
//! § 4: pruning never changes the recall result.

use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::filter::Filter;
use locus_kit::filter::RecallFrame;

use super::support::*;

// ---------------------------------------------------------------------------
// § 4 — Result-identity: pruning is an optimization, never a result change
// ---------------------------------------------------------------------------

#[test]
fn result_identity_pruned_vs_unpruned_scan_on_same_fixture() {
    // Pruning never changes the result: the row set equals what a full per-row
    // HasFeatureFlag filter (BitmapEvaluator) would return. Every hasVoice drawer
    // appears (no false exclusions) and no other drawer does (no false inclusions).
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);

    // Two hasVoice rooms, one hasImage room, one plain room.
    capture_with_flags(&estate, "a-voice", "room-a", DrawerFeatureFlags::HAS_VOICE, NOW + 1);
    capture_with_flags(&estate, "b-voice", "room-b", DrawerFeatureFlags::HAS_VOICE, NOW + 2);
    capture_with_flags(&estate, "c-image", "room-c", DrawerFeatureFlags::HAS_IMAGE, NOW + 3);
    capture_with_flags(&estate, "d-plain", "room-d", 0, NOW + 4);

    let frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    let rows = estate.recall(frame, NOW + 5).collect_all();

    // Exactly the two hasVoice drawers must appear.
    let mut contents: Vec<&str> = rows.iter().map(|d| d.content.as_str()).collect();
    contents.sort_unstable();
    assert_eq!(
        contents,
        vec!["a-voice", "b-voice"],
        "result must equal the set a full per-row filter would return"
    );
}

#[test]
fn result_identity_many_rooms_all_hasvoice() {
    // When every room carries HAS_VOICE, no container is pruned and the
    // result equals the full estate — same as a non-pruning scan.
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);

    for i in 0..8 {
        capture_with_flags(
            &estate,
            &format!("v{i}"),
            &format!("room-{i}"),
            DrawerFeatureFlags::HAS_VOICE,
            NOW + i,
        );
    }

    let frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    let rows = estate.recall(frame, NOW + 100).collect_all();
    assert_eq!(rows.len(), 8, "all 8 hasVoice drawers must be returned");
}
