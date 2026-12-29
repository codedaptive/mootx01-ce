use serving_lib::ConcurrencyGate;
use std::sync::{mpsc, Arc};
use std::time::Duration;

#[test]
fn wait_for_slot_blocks_until_release_and_counts_admitted() {
    let gate = ConcurrencyGate::new(1, 1);
    assert!(gate.try_acquire());
    assert_eq!(gate.current_depth(), 1);
    assert!(gate.try_enqueue());
    assert_eq!(gate.current_depth(), 2);
    assert!(!gate.try_enqueue());
    assert_eq!(gate.current_depth(), 2);

    let (started_tx, started_rx) = mpsc::channel();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (finish_tx, finish_rx) = mpsc::channel();
    let worker_gate = Arc::clone(&gate);
    let worker = std::thread::spawn(move || {
        started_tx.send(()).unwrap();
        worker_gate.wait_for_slot();
        entered_tx.send(()).unwrap();
        finish_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        worker_gate.release();
    });

    started_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let blocked = entered_rx.recv_timeout(Duration::from_millis(100));
    gate.release();
    assert_eq!(blocked, Err(mpsc::RecvTimeoutError::Timeout));
    entered_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_eq!(gate.current_depth(), 1);
    finish_tx.send(()).unwrap();
    worker.join().unwrap();
    assert_eq!(gate.current_depth(), 0);
}

#[test]
fn wait_for_slot_drains_contended_waves_without_exceeding_cap() {
    const CAP: usize = 4;
    const ADMITTED: usize = 24;
    let gate = ConcurrencyGate::new(CAP, ADMITTED);
    let (entered_tx, entered_rx) = mpsc::channel();
    let mut releases = Vec::new();
    let mut workers = Vec::new();

    for id in 0..ADMITTED {
        assert!(gate.try_enqueue());
        let worker_gate = Arc::clone(&gate);
        let entered_tx = entered_tx.clone();
        let (release_tx, release_rx) = mpsc::channel();
        releases.push(release_tx);
        workers.push(std::thread::spawn(move || {
            worker_gate.wait_for_slot();
            entered_tx.send(id).unwrap();
            release_rx.recv_timeout(Duration::from_secs(10)).unwrap();
            worker_gate.release();
        }));
    }
    drop(entered_tx);
    assert_eq!(gate.current_depth(), ADMITTED);
    for _ in 0..ADMITTED / CAP {
        let mut wave = Vec::new();
        for _ in 0..CAP {
            wave.push(entered_rx.recv_timeout(Duration::from_secs(10)).unwrap());
        }
        assert_eq!(entered_rx.recv_timeout(Duration::from_millis(100)), Err(mpsc::RecvTimeoutError::Timeout));
        for id in wave {
            releases[id].send(()).unwrap();
        }
    }
    for worker in workers {
        worker.join().unwrap();
    }
    assert_eq!(gate.current_depth(), 0);
}
