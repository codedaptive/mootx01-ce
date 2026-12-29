use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use super::{spawn_named, Polled, ReapPolicy};

/// Hand a killed child that has outlived the reap deadline to a detached
/// thread that polls until its exit is confirmed, or until a poll fails (the
/// pid may no longer be this process's child). For a teardown, which has no
/// pending stop to keep: it signals nothing and records nothing. If the OS
/// refuses the thread the child stays unreaped until this process exits, which
/// is reported on standard error.
pub(super) fn reap_in_background(process: &Arc<Mutex<Child>>, policy: &ReapPolicy) {
    let (process, policy) = (Arc::clone(process), policy.clone());
    let started = spawn_named("mootai-reap", move || {
        while matches!(policy.try_wait(&mut process.lock().unwrap_or_else(|poisoned| poisoned.into_inner()), true),
                       Polled::Running) {
            // 100 ms, slower than the 10 ms of `kill_now` and `kill_and_reap`:
            // nobody waits on this detached thread (the teardown has gone on, and
            // no pending count or start depends on it), so it polls a child
            // that has already outlived its reap deadline less often.
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    if let Err(error) = started {
        eprintln!("mootai: no thread to reap a killed child ({error}); it stays unreaped until this process exits");
    }
}
