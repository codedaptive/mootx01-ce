// codechi:test zit
// ─── unit tests (pure merge logic) ────────────────────────────────────────────

use super::*;

mod support;
use support::*;

/// An update whose changed columns are all excluded ships nothing, even
/// though its values carry the whole merged row.
#[test]
fn an_update_of_excluded_columns_only_is_storm_killed() {
    let excluded = HashSet::from(["quality_rank".to_string()]);
    assert!(outbound_strip_change(update(Some(&["quality_rank"])), &excluded, "id").is_none());
    let shipped = outbound_strip_change(update(Some(&["quality_rank", "outcome"])), &excluded, "id")
        .expect("a change to a synced column ships");
    assert!(!shipped.values.unwrap().contains_key("quality_rank"), "the excluded column is stripped");
    // Unknown changed columns: the classic rule keeps the row's synced columns.
    assert!(outbound_strip_change(update(None), &excluded, "id").is_some());
}
