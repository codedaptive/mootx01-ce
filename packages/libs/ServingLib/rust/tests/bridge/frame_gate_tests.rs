// codechi:test zit
use serving_lib::FrameGate;

#[test]
fn acquire_and_release_track_count() {
    let gate = FrameGate::new(4);
    assert_eq!(gate.in_flight(), 0);
    gate.acquire();
    gate.acquire();
    gate.acquire();
    assert_eq!(gate.in_flight(), 3);
    gate.acquire();
    assert_eq!(gate.in_flight(), 4);
    gate.release();
    gate.release();
    assert_eq!(gate.in_flight(), 2);
    gate.release();
    gate.release();
    assert_eq!(gate.in_flight(), 0);
}

#[test]
fn released_slots_restore_throughput() {
    let gate = FrameGate::new(3);
    for _ in 0..3 {
        gate.acquire();
    }
    for _ in 0..3 {
        gate.release();
    }
    for _ in 0..3 {
        gate.acquire();
    }
    assert_eq!(gate.in_flight(), 3);
}

#[test]
fn unmatched_release_leaves_capacity_unchanged() {
    let gate = FrameGate::new(2);
    gate.release();
    assert_eq!(gate.in_flight(), 0);
    gate.acquire();
    gate.acquire();
    assert_eq!(gate.in_flight(), 2);
}
