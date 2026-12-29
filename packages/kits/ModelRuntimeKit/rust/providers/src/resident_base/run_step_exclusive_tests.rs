// codechi:test zut
use super::run_step_exclusive::run_step_exclusive;
use model_runtime_kit::RuntimeFailure;
use std::sync::{atomic::{AtomicUsize, Ordering}, Barrier, Mutex, TryLockError};

#[test]
fn run_step_exclusive_holds_lock_and_refuses_missing_session() {
    let session = Mutex::new(());
    assert_eq!(run_step_exclusive(Some(&session), |_| {
        assert!(matches!(session.try_lock(), Err(TryLockError::WouldBlock)));
        Ok(())
    }), Ok(()));
    assert_eq!(run_step_exclusive(None::<&Mutex<()>>, |_| Ok(())), Err(RuntimeFailure::UnsupportedPackage));

    let start = Barrier::new(4);
    let holders = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let events = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for id in 0..4 {
            let session = &session;
            let start = &start;
            let holders = &holders;
            let peak = &peak;
            let events = &events;
            scope.spawn(move || {
                start.wait();
                for _ in 0..25 {
                    run_step_exclusive(Some(session), |_| {
                        let count = holders.fetch_add(1, Ordering::SeqCst) + 1;
                        peak.fetch_max(count, Ordering::SeqCst);
                        events.lock().unwrap().push((true, id));
                        for _ in 0..3 { std::thread::yield_now(); }
                        events.lock().unwrap().push((false, id));
                        holders.fetch_sub(1, Ordering::SeqCst);
                        Ok(())
                    }).unwrap();
                }
            });
        }
    });
    assert_eq!(peak.load(Ordering::SeqCst), 1);
    let events = events.into_inner().unwrap();
    assert_eq!(events.len(), 200);
    for pair in events.chunks_exact(2) {
        assert_eq!(pair[0].0, true);
        assert_eq!(pair[1], (false, pair[0].1));
    }
}
