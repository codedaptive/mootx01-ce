// codechi:test rit
use super::is_valid_action;
use crate::test_support::community::review::drawer;
use locus_kit::adjectives::AdjectiveSensitivity::Normal;

#[test]
fn action_matches_active_drawer_but_not_tombstone_or_system_origin() {
    let mut row = drawer("record", 0, "s", "c", Normal, false);
    let action = "ad9cf02b-661d-5ef3-a03d-0997c4c82a58";
    assert!(is_valid_action(action, "session", &[row.clone()]));
    assert!(!is_valid_action(action, "other-session", &[row.clone()]));
    row.tombstoned_at = Some(1);
    assert!(!is_valid_action(action, "session", &[row.clone()]));
    row.tombstoned_at = None;
    row.added_by = "system:maintenance".into();
    assert!(!is_valid_action(action, "session", &[row]));
}

#[test]
fn action_beyond_first_twenty_sorted_drawers_is_invalid() {
    let drawers: Vec<_> = (1..=21).rev().map(|i| drawer(&format!("{i:02}"), 0, "s", "c", Normal, false)).collect();
    let twentieth = crate::review::derive_id(&["action", "session", "20"]);
    let twenty_first = crate::review::derive_id(&["action", "session", "21"]);
    assert!(is_valid_action(&twentieth, "session", &drawers));
    assert!(!is_valid_action(&twenty_first, "session", &drawers));
}
