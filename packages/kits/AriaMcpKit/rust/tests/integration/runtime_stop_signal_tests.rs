// codechi:test zit
// Integration group: these wait on a real thread or a real clock timeout.
use std::{sync::mpsc, thread, time::Duration};
use aria_mcp::runtime::StopSignalCloser;

#[test]
fn wait_returns_after_close() {
    let (closer, signal) = StopSignalCloser::new();
    let (tx, rx) = mpsc::channel();
    let thread = thread::spawn(move || { signal.wait(); tx.send(()).unwrap(); });
    closer.close();
    rx.recv_timeout(Duration::from_secs(10)).expect("wait must return after close");
    thread.join().unwrap();
}

#[test]
fn timeout_is_false_while_open() {
    let (_closer, signal) = StopSignalCloser::new();
    assert!(!signal.wait_timeout(Duration::from_millis(10)));
}

#[test]
fn timeout_is_true_once_closed() {
    let (closer, signal) = StopSignalCloser::new();
    closer.close();
    assert!(signal.wait_timeout(Duration::from_millis(10)));
}
