// codechi:test zit
use crate::adjectives::State;

// --- State raw values (bits 0–5, cookbook §2.3 scale-gapped) ---

#[test]
fn state_raw_values_match_cookbook_section_2_3() {
    // Cluster A — active / becoming.
    assert_eq!(State::Active.raw_value(), 0);
    assert_eq!(State::Pending.raw_value(), 1);
    assert_eq!(State::Contested.raw_value(), 2);
    assert_eq!(State::Accepted.raw_value(), 3);
    // Cluster B — superseded / historical.
    assert_eq!(State::Superseded.raw_value(), 16);
    assert_eq!(State::Decayed.raw_value(), 17);
    assert_eq!(State::Withdrawn.raw_value(), 18);
    assert_eq!(State::Expired.raw_value(), 19);
    // Cluster C — terminal.
    assert_eq!(State::Rejected.raw_value(), 32);
    assert_eq!(State::Tombstoned.raw_value(), 33);
}

#[test]
fn state_roundtrip_all_ten_cases() {
    for v in [0i64, 1, 2, 3, 16, 17, 18, 19, 32, 33] {
        assert_eq!(
            State::from_raw(v).raw_value(),
            v,
            "round-trip failed for raw {v}"
        );
    }
}

/// Unknown / reserved raw values decode to Rejected, which is outside the
/// believed set (Active, Pending, Contested, Accepted), so a reserved row
/// is never read as current belief.
#[test]
fn state_reserved_fails_closed_to_rejected() {
    // Per-cluster gaps and beyond-spec values.
    for v in [4i64, 15, 20, 31, 34, 63, -1, 100] {
        assert_eq!(
            State::from_raw(v),
            State::Rejected,
            "expected Rejected fail-closed decode for raw {v}"
        );
    }
}

/// Cookbook §2.3 cluster predicate: `(state >> 4) & 0x3` resolves
/// 0=Cluster A, 1=Cluster B, 2=Cluster C.
#[test]
fn state_cluster_predicate() {
    for s in [
        State::Active,
        State::Pending,
        State::Contested,
        State::Accepted,
    ] {
        assert_eq!(
            (s.raw_value() >> 4) & 0x3,
            0,
            "{s:?} should be in Cluster A"
        );
    }
    for s in [
        State::Superseded,
        State::Decayed,
        State::Withdrawn,
        State::Expired,
    ] {
        assert_eq!(
            (s.raw_value() >> 4) & 0x3,
            1,
            "{s:?} should be in Cluster B"
        );
    }
    for s in [State::Rejected, State::Tombstoned] {
        assert_eq!(
            (s.raw_value() >> 4) & 0x3,
            2,
            "{s:?} should be in Cluster C"
        );
    }
}
