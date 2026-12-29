use std::process::Child;
use std::sync::{Mutex, Weak};
use std::time::{Duration, Instant};
use super::{record_overdue, OverdueStop, Polled, ReapPolicy, Shared};

pub(super) fn kill_and_reap(process: &Mutex<Child>, process_id: u32, shared: &Weak<Shared>, policy: &ReapPolicy,
                 signalled: &mut bool, reap_deadline: &mut Option<Instant>) {
    let mut overdue = false;
    loop {
        let polled = policy.look(&mut process.lock().unwrap_or_else(|poisoned| poisoned.into_inner()), signalled);
        // Armed once, right after the first look: that look is the kill phase's
        // first, and the SIGKILL has gone when it read the child running.
        let reap_deadline = *reap_deadline.get_or_insert_with(|| Instant::now() + policy.period);
        match polled {
            Polled::Exited => return,
            Polled::Running | Polled::Failed(_) => {
                if !overdue && Instant::now() >= reap_deadline {
                    overdue = true;
                    record_overdue(shared, OverdueStop { process_id, waited_seconds: policy.period.as_secs_f64() });
                }
                // 10 ms between looks, as in `kill_now`: starts may be waiting on
                // this stop in `ready_child` until the reap or the deadline, so
                // this thread sees either within about 10 ms; the `Child` mutex
                // is free between looks.
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}
