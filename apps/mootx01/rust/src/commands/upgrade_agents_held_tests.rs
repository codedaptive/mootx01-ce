// codechi:test zut
//! Twin of the Swift port's `UpgradeAgentsWiringTests` marker cases.

use super::*;

#[test]
fn held_marker_requires_exactly_one() {
    assert_eq!(CHILD_ENV_KEY, "MOOTX01_UPGRADE_AGENTS_HELD");
    let rows: [(Option<&str>, bool); 8] = [
        (Some("1"), true),
        (Some(""), false),
        (Some("0"), false),
        (Some("true"), false),
        (Some(" 1"), false),
        (Some("1 "), false),
        (Some("01"), false),
        (None, false),
    ];
    for (value, held) in rows {
        assert_eq!(agents_held_by_parent(value), held, "{value:?}");
    }
}
