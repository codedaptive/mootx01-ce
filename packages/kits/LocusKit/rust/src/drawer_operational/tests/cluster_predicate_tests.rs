// codechi:test zit
use super::sample;

#[test]
fn is_currently_believed_cluster_a_states() {
    use crate::adjectives::State;
    // All four Cluster A states must return true.
    for s in [State::Active, State::Pending, State::Contested, State::Accepted] {
        let mut d = sample();
        d.adjective_bitmap = s.raw_value();
        assert!(
            d.is_currently_believed(),
            "{s:?} must be in Cluster A (isCurrentlyBelieved)"
        );
    }
}

#[test]
fn is_currently_believed_false_for_cluster_b_and_c() {
    use crate::adjectives::State;
    // Cluster B and C states must return false.
    for s in [
        State::Superseded,
        State::Decayed,
        State::Withdrawn,
        State::Expired,
        State::Rejected,
        State::Tombstoned,
    ] {
        let mut d = sample();
        d.adjective_bitmap = s.raw_value();
        assert!(
            !d.is_currently_believed(),
            "{s:?} must NOT be in Cluster A"
        );
    }
}

#[test]
fn is_knew_past_cluster_b_states() {
    use crate::adjectives::State;
    // All four Cluster B states must return true.
    for s in [
        State::Superseded,
        State::Decayed,
        State::Withdrawn,
        State::Expired,
    ] {
        let mut d = sample();
        d.adjective_bitmap = s.raw_value();
        assert!(d.is_knew_past(), "{s:?} must be in Cluster B (isKnewPast)");
    }
}

#[test]
fn is_knew_past_false_for_cluster_a_and_c() {
    use crate::adjectives::State;
    for s in [
        State::Active,
        State::Pending,
        State::Contested,
        State::Accepted,
        State::Rejected,
        State::Tombstoned,
    ] {
        let mut d = sample();
        d.adjective_bitmap = s.raw_value();
        assert!(!d.is_knew_past(), "{s:?} must NOT be in Cluster B");
    }
}

#[test]
fn is_terminal_cluster_c_states() {
    use crate::adjectives::State;
    // Both Cluster C states must return true.
    for s in [State::Rejected, State::Tombstoned] {
        let mut d = sample();
        d.adjective_bitmap = s.raw_value();
        assert!(d.is_terminal(), "{s:?} must be in Cluster C (isTerminal)");
    }
}

#[test]
fn is_terminal_false_for_cluster_a_and_b() {
    use crate::adjectives::State;
    for s in [
        State::Active,
        State::Pending,
        State::Contested,
        State::Accepted,
        State::Superseded,
        State::Decayed,
        State::Withdrawn,
        State::Expired,
    ] {
        let mut d = sample();
        d.adjective_bitmap = s.raw_value();
        assert!(!d.is_terminal(), "{s:?} must NOT be in Cluster C");
    }
}

/// The three cluster predicates are mutually exclusive and collectively
/// exhaustive for every defined State value.
#[test]
fn cluster_predicates_mutually_exclusive_exhaustive() {
    use crate::adjectives::State;
    let all_states = [
        State::Active,
        State::Pending,
        State::Contested,
        State::Accepted,
        State::Superseded,
        State::Decayed,
        State::Withdrawn,
        State::Expired,
        State::Rejected,
        State::Tombstoned,
    ];
    for s in all_states {
        let mut d = sample();
        d.adjective_bitmap = s.raw_value();
        let true_count = [
            d.is_currently_believed(),
            d.is_knew_past(),
            d.is_terminal(),
        ]
        .iter()
        .filter(|&&b| b)
        .count();
        assert_eq!(
            true_count, 1,
            "{s:?}: expected exactly 1 cluster predicate true, got {true_count}"
        );
    }
}
