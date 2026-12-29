// codechi:test zut
//! Twin of the Swift port's `UpgradeAgentsWiringTests` child-argument cases.

use super::*;

#[test]
fn child_arguments() {
    let rows: [(Option<&str>, bool, bool, &[&str]); 4] = [
        (None, false, false, &["upgrade", "--converge-only", "--yes"]),
        (None, false, true, &["upgrade", "--converge-only", "--yes", "--no-restart"]),
        (Some("work"), true, false, &["upgrade", "--converge-only", "--yes", "--db", "work", "--no-restart"]),
        (Some("work"), true, true, &["upgrade", "--converge-only", "--yes", "--db", "work", "--no-restart"]),
    ];
    for (db, no_restart, held, expected) in rows {
        assert_eq!(convergence_child_arguments(db, no_restart, held), expected, "{db:?} {no_restart} {held}");
    }
}
