// codechi:test zit
use serving_lib::ConcurrencyGate;

#[test]
fn concurrency_gate_balanced_acquire_release() {
    let gate = ConcurrencyGate::new(4, 8);
    assert_eq!((gate.max_concurrent, gate.max_queued), (4, 8));
    assert!(gate.try_acquire());
    assert_eq!(gate.current_depth(), 1);
    gate.release();
    assert_eq!(gate.current_depth(), 0);
}

#[test]
fn concurrency_gate_zero_queue_sheds_on_third() {
    let gate = ConcurrencyGate::new(2, 0);
    assert!(gate.try_acquire());
    assert!(gate.try_acquire());
    assert!(!gate.try_acquire());
    assert_eq!(gate.current_depth(), 2);
    gate.release();
    gate.release();
    assert_eq!(gate.current_depth(), 0);
}

#[test]
fn saturation_try_enqueue_is_non_blocking() {
    let gate = ConcurrencyGate::new(1, 1);
    assert!(gate.try_enqueue());
    assert!(gate.try_enqueue());
    assert_eq!(gate.current_depth(), 2);
    assert!(!gate.try_enqueue());
    assert_eq!(gate.current_depth(), 2);
    gate.release();
    gate.release();
    assert_eq!(gate.current_depth(), 0);
}
