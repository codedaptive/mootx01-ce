// codechi:test zit
// Over 150 lines: hlc's whole test module, kept in one file so test IDs stay hlc::tests::<name>.

use super::*;

/// Twin of `hlcWireKeys` in HLCTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn hlc_wire_keys() {
    let hlc = HLC::new(1000, 2, 3);
    let wire = serde_json::json!({"physicalTime": 1000, "logicalCount": 2, "nodeID": 3});
    assert_eq!(serde_json::to_value(hlc).unwrap(), wire);
    assert_eq!(serde_json::from_value::<HLC>(wire).unwrap(), hlc);
}

#[test]
fn diagnosis_vector_carries_counter() {
    let mut g = HLCGenerator::with_state(7, 100, 0);
    let first = g.send(100).unwrap();
    assert_eq!(first, HLC::new(100, 1, 7));
    assert_eq!(g.current_time(), first);
    let second = g.receive(&HLC::new(100, i32::MAX, 8), 100).unwrap();
    assert_eq!(second, HLC::new(101, 0, 7));
    assert_eq!(g.current_time(), second);
    let third = g.receive(&HLC::new(100, 0, 8), 100).unwrap();
    assert_eq!(third, HLC::new(101, 1, 7));
    assert_eq!(g.current_time(), third);
}

#[test]
fn send_carries_at_counter_max() {
    let mut g = HLCGenerator::with_state(7, 100, i32::MAX);
    let last = g.current_time();
    let stamp = g.send(100).unwrap();
    assert_eq!(stamp, HLC::new(101, 0, 7));
    assert!(stamp > last);
    assert_eq!(g.current_time(), stamp);
}

#[test]
fn receive_both_at_max_carries() {
    let mut g = HLCGenerator::with_state(7, 100, i32::MAX);
    let last = g.current_time();
    let remote = HLC::new(100, i32::MAX, 8);
    let stamp = g.receive(&remote, 100).unwrap();
    assert_eq!(stamp, HLC::new(101, 0, 7));
    assert!(stamp > last && stamp > remote);
    assert_eq!(g.current_time(), stamp);
}

/// Twin of `receiveBothAtMaxTakesLargerCounter` in HLCGeneratorTests.swift.
#[test]
fn receive_both_at_max_takes_larger_counter() {
    let mut remote_larger = HLCGenerator::with_state(7, 100, 3);
    let stamp = remote_larger.receive(&HLC::new(100, 5, 8), 50);
    assert_eq!(stamp, Ok(HLC::new(100, 6, 7)));
    assert_eq!(remote_larger.current_time(), HLC::new(100, 6, 7));

    let mut local_larger = HLCGenerator::with_state(7, 100, 5);
    let stamp = local_larger.receive(&HLC::new(100, 3, 8), 50);
    assert_eq!(stamp, Ok(HLC::new(100, 6, 7)));
    assert_eq!(local_larger.current_time(), HLC::new(100, 6, 7));
}

#[test]
fn receive_local_at_max_carries() {
    let mut g = HLCGenerator::with_state(7, 100, i32::MAX);
    let last = g.current_time();
    let remote = HLC::new(99, 4, 8);
    let stamp = g.receive(&remote, 100).unwrap();
    assert_eq!(stamp, HLC::new(101, 0, 7));
    assert!(stamp > last && stamp > remote);
    assert_eq!(g.current_time(), stamp);
}

#[test]
fn receive_remote_at_max_carries() {
    let mut g = HLCGenerator::with_state(7, 99, 4);
    let last = g.current_time();
    let remote = HLC::new(100, i32::MAX, 8);
    let stamp = g.receive(&remote, 100).unwrap();
    assert_eq!(stamp, HLC::new(101, 0, 7));
    assert!(stamp > last && stamp > remote);
    assert_eq!(g.current_time(), stamp);
}

#[test]
fn advanced_carries_at_counter_max() {
    let last = HLC::new(100, i32::MAX, 7);
    let stamp = last.advanced().unwrap();
    assert_eq!(stamp, HLC::new(101, 0, 7));
    assert!(stamp > last);
    assert_eq!(HLC::new(100, 5, 7).advanced().unwrap(), HLC::new(100, 6, 7));
}

#[test]
fn send_refuses_at_top_of_range() {
    let mut g = HLCGenerator::with_state(7, i64::MAX, i32::MAX);
    let top = HLC::new(i64::MAX, i32::MAX, 7);
    assert_eq!(g.send(i64::MAX), Err(HLCError::CounterExhausted));
    assert_eq!(g.current_time(), top);
    assert_eq!(g.send(0), Err(HLCError::CounterExhausted));
    assert_eq!(g.current_time(), top);
}

#[test]
fn receive_refuses_at_top_of_range() {
    let mut both_local = HLCGenerator::with_state(7, i64::MAX, i32::MAX);
    assert_eq!(
        both_local.receive(&HLC::new(i64::MAX, 0, 8), 0),
        Err(HLCError::CounterExhausted)
    );
    assert_eq!(both_local.current_time(), HLC::new(i64::MAX, i32::MAX, 7));

    let mut both_remote = HLCGenerator::with_state(7, i64::MAX, 0);
    assert_eq!(
        both_remote.receive(&HLC::new(i64::MAX, i32::MAX, 8), 0),
        Err(HLCError::CounterExhausted)
    );
    assert_eq!(both_remote.current_time(), HLC::new(i64::MAX, 0, 7));

    let mut local = HLCGenerator::with_state(7, i64::MAX, i32::MAX);
    assert_eq!(
        local.receive(&HLC::new(5, 0, 8), 5),
        Err(HLCError::CounterExhausted)
    );
    assert_eq!(local.current_time(), HLC::new(i64::MAX, i32::MAX, 7));

    let mut remote = HLCGenerator::with_state(7, 100, 0);
    assert_eq!(
        remote.receive(&HLC::new(i64::MAX, i32::MAX, 8), 100),
        Err(HLCError::CounterExhausted)
    );
    assert_eq!(remote.current_time(), HLC::new(100, 0, 7));
    assert_eq!(remote.send(100), Ok(HLC::new(100, 1, 7)));
}

#[test]
fn advanced_refuses_at_top_of_range() {
    assert_eq!(
        HLC::new(i64::MAX, i32::MAX, 7).advanced(),
        Err(HLCError::CounterExhausted)
    );
}

#[test]
fn monotonic_within_same_millisecond() {
    let mut g = HLCGenerator::new(7);
    let a = g.send(1000).unwrap();
    let b = g.send(1000).unwrap();
    let c = g.send(1000).unwrap();
    assert!(a < b);
    assert!(b < c);
    assert_eq!(a.physical_time, 1000);
    assert_eq!(b.physical_time, 1000);
    assert_eq!(c.physical_time, 1000);
    assert_eq!(a.logical_count, 0);
    assert_eq!(b.logical_count, 1);
    assert_eq!(c.logical_count, 2);
}

#[test]
fn physical_advance_resets_logical() {
    let mut g = HLCGenerator::new(7);
    let _ = g.send(1000).unwrap();
    let _ = g.send(1000).unwrap();
    let c = g.send(2000).unwrap();
    assert_eq!(c.physical_time, 2000);
    assert_eq!(c.logical_count, 0);
}

#[test]
fn receive_advances_past_remote() {
    let mut g = HLCGenerator::new(7);
    let _ = g.send(1000).unwrap();
    let remote = HLC::new(5000, 10, 99);
    let t = g.receive(&remote, 500).unwrap();
    // Our local wall (500) is behind both ours (1000) and remote (5000),
    // so max_physical = remote.physical_time = 5000.
    assert_eq!(t.physical_time, 5000);
    // logical = remote.logical + 1 = 11.
    assert_eq!(t.logical_count, 11);
    assert_eq!(t.node_id, 7);
}

#[test]
fn total_order_uses_node_id_as_tiebreaker() {
    let a = HLC::new(1000, 5, 1);
    let b = HLC::new(1000, 5, 2);
    assert!(a < b);
}

#[test]
fn order_ranks_physical_then_logical_then_node() {
    let a = HLC::new(1000, 9, 9);
    let b = HLC::new(1001, 0, 0);
    let c = HLC::new(1000, 0, 9);
    let d = HLC::new(1000, 1, 0);
    assert!(a < b);
    assert!(!(b < a));
    assert!(c < d);
    assert!(!(d < c));
    assert!(d < b);
    assert!(!(b < d));
}

#[test]
fn wire_round_trip() {
    let t = HLC::new(0x1234_5678_9ABC, 42, 7);
    let wire = t.wire_bytes();
    let back = HLC::from_wire_bytes(&wire).unwrap();
    assert_eq!(t, back);
}

#[test]
fn causality_preserved_across_replicas() {
    // Replica A sends event X. Replica B receives X then sends Y.
    // HLC(X) < HLC(Y) must hold.
    let mut a = HLCGenerator::new(1);
    let mut b = HLCGenerator::new(2);
    let x = a.send(1000).unwrap();
    let _ = b.receive(&x, 900).unwrap();  // B's clock is slightly behind
    let y = b.send(900).unwrap();
    assert!(x < y);
}
