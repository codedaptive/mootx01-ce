// codechi:test zit
use super::*;

/// Twin of `rowStateWireRawValues` in RowStateTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn row_state_wire_raw_values() {
    for (state, raw) in [
        (RowState::Active, 0), (RowState::Pending, 1),
        (RowState::Contested, 2), (RowState::Accepted, 3),
        (RowState::Superseded, 16), (RowState::Decayed, 17),
        (RowState::Withdrawn, 18), (RowState::Expired, 19),
        (RowState::Rejected, 32), (RowState::Tombstoned, 33),
    ] {
        assert_eq!(serde_json::to_value(state).unwrap(), serde_json::json!(raw));
        assert_eq!(serde_json::from_value::<RowState>(serde_json::json!(raw)).unwrap(), state);
    }
}

/// Twin of `rowStateDecodeRefusesUndefinedRaws` in RowStateTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn row_state_decode_refuses_undefined_raws() {
    for raw in [4, 15, 20, 31, 34, 255] {
        assert!(serde_json::from_value::<RowState>(serde_json::json!(raw)).is_err(), "raw {raw}");
    }
}

/// Twin of `rowStateFromRawRefusals` in RowStateTests.swift.
#[test]
fn row_state_from_raw_refusals() {
    let defined = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33];
    for raw in 0..=255u8 {
        assert_eq!(RowState::from_raw(raw).is_some(), defined.contains(&raw), "raw {raw}");
    }
}

/// Twin of `rowVerbWireStrings` in RowVerbTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn row_verb_wire_strings() {
    for (verb, text) in [
        (RowVerb::Capture, "capture"), (RowVerb::Observe, "observe"),
        (RowVerb::Mutate, "mutate"), (RowVerb::Retract, "retract"),
        (RowVerb::Promote, "promote"), (RowVerb::Reject, "reject"),
        (RowVerb::Supersede, "supersede"), (RowVerb::Decay, "decay"),
        (RowVerb::Expire, "expire"), (RowVerb::Contest, "contest"),
        (RowVerb::ResolveContest, "resolveContest"), (RowVerb::Tombstone, "tombstone"),
    ] {
        assert_eq!(serde_json::to_value(verb).unwrap(), serde_json::json!(text));
        assert_eq!(serde_json::from_value::<RowVerb>(serde_json::json!(text)).unwrap(), verb);
    }
    assert!(serde_json::from_value::<RowVerb>(serde_json::json!("ResolveContest")).is_err());
}

#[test]
fn scale_gapped_raw_values() {
    assert_eq!(RowState::Active as u8, 0);
    assert_eq!(RowState::Pending as u8, 1);
    assert_eq!(RowState::Contested as u8, 2);
    assert_eq!(RowState::Accepted as u8, 3);
    assert_eq!(RowState::Superseded as u8, 16);
    assert_eq!(RowState::Decayed as u8, 17);
    assert_eq!(RowState::Withdrawn as u8, 18);
    assert_eq!(RowState::Expired as u8, 19);
    assert_eq!(RowState::Rejected as u8, 32);
    assert_eq!(RowState::Tombstoned as u8, 33);
}

/// The public `cluster()` accessor must equal the canonical
/// shift-and-mask `(raw>>4)&0x3` for every defined state, and the
/// believed/active partition must be exactly Cluster A.
#[test]
fn cluster_matches_shift_and_mask_for_every_state() {
    let all = [
        RowState::Active,
        RowState::Pending,
        RowState::Contested,
        RowState::Accepted,
        RowState::Superseded,
        RowState::Decayed,
        RowState::Withdrawn,
        RowState::Expired,
        RowState::Rejected,
        RowState::Tombstoned,
    ];
    for s in all {
        let expected = match ((s as u8) >> 4) & 0x3 {
            0 => RowStateCluster::A,
            1 => RowStateCluster::B,
            _ => RowStateCluster::C,
        };
        assert_eq!(s.cluster(), expected, "{s:?} cluster mismatch");
    }
    for s in [RowState::Active, RowState::Pending, RowState::Contested, RowState::Accepted] {
        assert_eq!(s.cluster(), RowStateCluster::A);
        assert!(s.is_active_cluster());
    }
    for s in [RowState::Superseded, RowState::Decayed, RowState::Withdrawn, RowState::Expired] {
        assert_eq!(s.cluster(), RowStateCluster::B);
        assert!(!s.is_active_cluster());
    }
    for s in [RowState::Rejected, RowState::Tombstoned] {
        assert_eq!(s.cluster(), RowStateCluster::C);
        assert!(!s.is_active_cluster());
    }
}

/// `cluster_of_raw_state` classifies every defined 6-bit raw and
/// returns None for every undefined gap raw (4–15, 20–31, 34–63).
/// A gap raw is explicitly None, never silently bucketed as active.
#[test]
fn cluster_of_raw_state_covers_all_raws() {
    for raw in 0u8..=63 {
        let got = RowState::cluster_of_raw_state(raw);
        match RowState::from_raw(raw) {
            Some(state) => assert_eq!(got, Some(state.cluster())),
            None => assert_eq!(got, None, "gap raw {raw} must be None, not a cluster"),
        }
    }
}

/// The named active boundary equals the cluster-B floor (16), and a
/// `raw < ACTIVE_CLUSTER_UPPER_BOUND_RAW` storage predicate agrees
/// with the automaton (`cluster_of_raw_state(raw).is_active()`) on
/// every defined raw. Storage predicates use this constant because
/// they cannot call the classifier; this test pins them to the same
/// automaton boundary. (Undefined gap raws 4–15 are the only place
/// the two could diverge — there the automaton is authoritative and
/// no real row ever carries such a raw.)
#[test]
fn active_boundary_matches_cluster_for_defined_raws() {
    assert_eq!(RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW, 16);
    assert_eq!(
        RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW,
        RowState::Superseded as u8
    );
    for raw in 0u8..=63 {
        if let Some(cluster) = RowState::cluster_of_raw_state(raw) {
            let predicate = raw < RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW;
            assert_eq!(
                predicate,
                cluster.is_active(),
                "defined raw {raw}: storage predicate (< {}) must match automaton active-cluster",
                RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW
            );
        }
    }
}
