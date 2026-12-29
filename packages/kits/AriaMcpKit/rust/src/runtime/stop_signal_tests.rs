// codechi:test zit
// Unit group: pure tests of StopSignalCloser and StopSignal, with no thread or clock.
use super::StopSignalCloser;

#[test]
fn initially_open() {
    let (_closer, signal) = StopSignalCloser::new();
    assert!(!signal.is_stopped());
}

#[test]
fn close_stops_signal() {
    let (closer, signal) = StopSignalCloser::new();
    closer.close();
    assert!(signal.is_stopped());
}

#[test]
fn dropping_closer_stops_signal() {
    let (closer, signal) = StopSignalCloser::new();
    drop(closer);
    assert!(signal.is_stopped());
}

#[test]
fn clones_observe_close() {
    let (closer, signal) = StopSignalCloser::new();
    let clone = signal.clone();
    closer.close();
    assert!(clone.is_stopped());
    assert!(signal.is_stopped());
}
