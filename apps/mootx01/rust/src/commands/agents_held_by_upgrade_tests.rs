// codechi:test zit
//! Tests of the process-wide upgrade-hold flag.

use super::*;

#[test]
fn held_by_upgrade_flag_round_trips() {
    assert!(!agents_held_by_upgrade());
    set_agents_held_by_upgrade(true);
    assert!(agents_held_by_upgrade());
    set_agents_held_by_upgrade(false);
    assert!(!agents_held_by_upgrade());
}
