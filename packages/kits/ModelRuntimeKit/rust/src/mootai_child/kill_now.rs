use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use super::{poll_failure_notice, reap_in_background, Polled, ReapPolicy};

pub(super) fn kill_now(process: &Arc<Mutex<Child>>, policy: &ReapPolicy, mut signalled: bool) {
    let mut deadline: Option<Instant> = None;
    loop {
        let polled = {
            let mut child = process.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let polled = policy.look(&mut child, &mut signalled);
            if let Polled::Failed(error) = &polled {
                eprintln!("{}", poll_failure_notice(child.id(), error, signalled));
            }
            polled
        };
        // Armed after the first look, which sent the SIGKILL if it read the child running.
        let deadline = *deadline.get_or_insert_with(|| Instant::now() + policy.period);
        match polled {
            Polled::Exited | Polled::Failed(_) => return,
            Polled::Running if Instant::now() >= deadline => {
                reap_in_background(process, policy);
                return;
            }
            // 10 ms between looks: the thread dropping `Shared` waits here, so a
            // child that exits soon after its SIGKILL is reaped without a long
            // sleep; the mutex is released between looks.
            Polled::Running => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}
