// codechi:test zit
//! § 3: container-aware recall prunes non-matching rooms.

use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::filter::Filter;
use locus_kit::filter::RecallFrame;

use super::support::*;

// ---------------------------------------------------------------------------
// § 3 — Container-aware recall
// ---------------------------------------------------------------------------

#[test]
fn recall_prunes_non_matching_container_and_returns_equivalent_rows() {
    // Setup: two drawers in two rooms.
    //   d1 in r1 with HAS_VOICE → room r1's OR has the hasVoice bit set.
    //   d2 in r2 with HAS_IMAGE only → room r2's OR lacks the hasVoice bit.
    //
    // Recall with [HasFeatureFlag(HAS_VOICE)]:
    //   - r2's fingerprint fails container_survives → r2 is pruned wholesale.
    //   - r1's fingerprint passes → r1's drawers are fetched and per-row evaluated.
    //   - Result: [d1] only.
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);

    capture_with_flags(&estate, "c-d1", "r1", DrawerFeatureFlags::HAS_VOICE, NOW + 1);
    capture_with_flags(&estate, "c-d2", "r2", DrawerFeatureFlags::HAS_IMAGE, NOW + 2);

    // Filter::Unconfirmed suppresses the default UserConfirmed insertion so
    // freshly captured drawers surface. The prune decision is driven by
    // HasFeatureFlag, which is orthogonal to the confirmation axis.
    let frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    let rows = estate.recall(frame, NOW + 3).collect_all();

    assert_eq!(rows.len(), 1, "only the hasVoice drawer survives the prune");
    assert_eq!(rows[0].content, "c-d1", "surviving row is d1 (hasVoice)");
}

#[test]
fn pruned_container_contributes_zero_rows() {
    // The pruned room's drawer is absent; the surviving room's drawer is present.
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);

    capture_with_flags(&estate, "voice", "voice-room", DrawerFeatureFlags::HAS_VOICE, NOW + 1);
    capture_with_flags(&estate, "image", "image-room", DrawerFeatureFlags::HAS_IMAGE, NOW + 2);

    let frame = RecallFrame::new(vec![
        Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE),
        Filter::Unconfirmed,
    ]);
    let rows = estate.recall(frame, NOW + 3).collect_all();

    let contents: Vec<&str> = rows.iter().map(|d| d.content.as_str()).collect();
    assert!(
        contents.contains(&"voice"),
        "voice drawer must be present"
    );
    assert!(
        !contents.contains(&"image"),
        "image-only drawer must be absent (pruned)"
    );
}
