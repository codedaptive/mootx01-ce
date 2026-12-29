// codechi:test zut
use std::sync::mpsc;
use std::thread;

use super::AdmissionGate;

enum Step {
    MarkOpened,
    Close,
}

#[test]
fn admits_by_lifecycle_state() {
    // (case, steps run on a new gate, admit_io admitted, admit_open admitted)
    let rows: [(&str, &[Step], bool, bool); 6] = [
        ("created", &[], false, true),
        ("opened", &[Step::MarkOpened], true, true),
        ("opened then closed", &[Step::MarkOpened, Step::Close], false, false),
        ("closed from created", &[Step::Close], false, false),
        ("mark_opened after close", &[Step::Close, Step::MarkOpened], false, false),
        ("closed twice", &[Step::MarkOpened, Step::Close, Step::Close], false, false),
    ];
    for (case, steps, io, open) in rows {
        let gate = AdmissionGate::default();
        for step in steps {
            match step {
                Step::MarkOpened => gate.mark_opened(),
                Step::Close => gate.close(),
            }
        }
        assert_eq!(gate.admit_io().is_some(), io, "{case}: admit_io");
        assert_eq!(gate.admit_open().is_some(), open, "{case}: admit_open");
    }
}

#[test]
fn close_waits_for_the_admitted_call() {
    let gate = AdmissionGate::default();
    gate.mark_opened();
    let admission = gate.admit_io().expect("an opened gate admits I/O");
    let (done_tx, done_rx) = mpsc::channel();
    thread::scope(|scope| {
        let gate = &gate;
        let closer = scope.spawn(move || {
            gate.close();
            done_tx.send(()).expect("the test holds the receiver");
        });
        // admit_io refuses once close() has marked the gate closed.
        while let Some(probe) = gate.admit_io() {
            drop(probe);
            thread::yield_now();
        }
        // Yield so a close() that wrongly returned while a call is admitted would have sent.
        for _ in 0..100 {
            thread::yield_now();
        }
        assert!(done_rx.try_recv().is_err(), "close returned while a call was admitted");
        drop(admission);
        closer.join().expect("closer thread");
    });
    assert!(done_rx.try_recv().is_ok(), "close returned after the admission was dropped");
}
