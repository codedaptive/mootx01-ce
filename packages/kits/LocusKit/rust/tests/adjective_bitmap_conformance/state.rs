// codechi:test zit
//! The State axis against the cookbook §2.8 verification table.
//!
//! State (cookbook §2.3 / §2.8 rows 1-10)

use locus_kit::adjectives::State;

const STATE_TABLE: &[(State, i64, usize)] = &[
    (State::Active, 0, 1),
    (State::Pending, 1, 2),
    (State::Contested, 2, 3),
    (State::Accepted, 3, 4),
    (State::Superseded, 16, 5),
    (State::Decayed, 17, 6),
    (State::Withdrawn, 18, 7),
    (State::Expired, 19, 8),
    (State::Rejected, 32, 9),
    (State::Tombstoned, 33, 10),
];

#[test]
fn state_raw_values_match_verification_table() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(state, expected, row) in STATE_TABLE {
        if state.raw_value() != expected {
            mismatches.push(format!(
                "§2.8 row {}: State::{:?} expected raw={}, got {}",
                row,
                state,
                expected,
                state.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "State diverges from cookbook §2.8:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn state_cluster_predicate_resolves_correctly() {
    let cluster_a = [
        State::Active,
        State::Pending,
        State::Contested,
        State::Accepted,
    ];
    let cluster_b = [
        State::Superseded,
        State::Decayed,
        State::Withdrawn,
        State::Expired,
    ];
    let cluster_c = [State::Rejected, State::Tombstoned];
    for s in &cluster_a {
        assert_eq!(
            (s.raw_value() >> 4) & 0x3,
            0,
            "{:?} should be in Cluster A",
            s
        );
    }
    for s in &cluster_b {
        assert_eq!(
            (s.raw_value() >> 4) & 0x3,
            1,
            "{:?} should be in Cluster B",
            s
        );
    }
    for s in &cluster_c {
        assert_eq!(
            (s.raw_value() >> 4) & 0x3,
            2,
            "{:?} should be in Cluster C",
            s
        );
    }
}
