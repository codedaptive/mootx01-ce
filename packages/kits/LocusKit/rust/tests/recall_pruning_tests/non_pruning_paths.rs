// codechi:test zit
//! § 6: a chain without a prunable filter returns every matching row.

use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::filter::Filter;
use locus_kit::filter::RecallFrame;

use super::support::*;

// ---------------------------------------------------------------------------
// § 6 — Non-pruning paths unchanged
// ---------------------------------------------------------------------------

#[test]
fn threshold_only_chain_still_returns_all_matching_rows() {
    // A chain without HasFeatureFlag takes the non-pruning path; all matching
    // rows are returned regardless of which rooms they live in.
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);

    capture_with_flags(&estate, "x", "rx", DrawerFeatureFlags::HAS_VOICE, NOW + 1);
    capture_with_flags(&estate, "y", "ry", DrawerFeatureFlags::HAS_IMAGE, NOW + 2);
    capture_with_flags(&estate, "z", "rz", 0, NOW + 3);

    // CurrentlyBelieve + Unconfirmed — no HasFeatureFlag, no container prune.
    let frame = RecallFrame::new(vec![Filter::CurrentlyBelieve, Filter::Unconfirmed]);
    let rows = estate.recall(frame, NOW + 4).collect_all();
    assert_eq!(rows.len(), 3, "non-pruning path returns all 3 drawers");
}
