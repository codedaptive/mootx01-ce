use serving_lib::{FrameGate, MAX_IN_FLIGHT_FRAMES};
use std::sync::{mpsc, Arc};
use std::time::Duration;

#[test]
fn acquire_blocks_seventeenth_frame_until_release() {
    assert_eq!(MAX_IN_FLIGHT_FRAMES, 16);
    let gate = FrameGate::new(MAX_IN_FLIGHT_FRAMES);
    assert_eq!(gate.in_flight(), 0);
    for expected in 1..=16 {
        gate.acquire();
        assert_eq!(gate.in_flight(), expected);
    }

    let (started_tx, started_rx) = mpsc::channel();
    let (acquired_tx, acquired_rx) = mpsc::channel();
    let worker_gate = Arc::clone(&gate);
    let worker = std::thread::spawn(move || {
        started_tx.send(()).unwrap();
        worker_gate.acquire();
        acquired_tx.send(worker_gate.in_flight()).unwrap();
    });
    started_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let blocked = acquired_rx.recv_timeout(Duration::from_millis(100));
    assert_eq!(gate.in_flight(), 16);
    gate.release();
    assert_eq!(blocked, Err(mpsc::RecvTimeoutError::Timeout));
    assert_eq!(acquired_rx.recv_timeout(Duration::from_secs(10)).unwrap(), 16);
    worker.join().unwrap();
    for expected in (0..16).rev() {
        gate.release();
        assert_eq!(gate.in_flight(), expected);
    }
}
