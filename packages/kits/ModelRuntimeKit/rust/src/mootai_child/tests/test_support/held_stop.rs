// Kept whole past 150 lines: the held-stop fixture the reap, poll-error and stop test files all use.
//! The held-stop fixture (S-196): a child whose post-kill reap the test holds,
//! with the requests it starts owned and joined.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use crate::protocol::{HealthRequest, WorkerRequest};
use crate::ModelRuntimeBackend;
use super::super::super::{MootAIBackend, MootAIModelChild, MootAIChildLimits, MootAIFailure};
use super::{ack, child_with, descriptor, end_and_reap, frames, scratch};

/// The graceful exit period and the reap deadline of the held stops (S-196):
/// 0.2 s each, so each gate runs well inside five seconds.
pub(in crate::mootai_child) const REAP_DEADLINE: Duration = Duration::from_millis(200);

/// How long a start during a held reap may take to be refused, measured from the
/// stop's start: graceful period plus reap deadline plus a one-second margin (S-196 G1).
/// It bounds latency claims only over intervals that contain no process start
/// (no shell spawn and no `next`); a wait that only receives an outcome uses `SETTLE`.
pub(in crate::mootai_child) const REFUSAL_WITHIN: Duration = Duration::from_millis(1_400);

pub(in crate::mootai_child) const SETTLE: Duration = Duration::from_secs(5);

/// The held stop's child (S-196). The first child answers the load of `p`
/// (request 1) and records its pid in `pid-1`. A replacement, started once
/// `started` exists, answers the load of `q` (request 2) and records `pid-2`.
/// Each then execs `sleep 30`, which ignores the end of its input, so a
/// graceful stop's period always runs out and the SIGKILL is what ends the
/// child within any gate's budget; the 30 s sleep is only a finite safety
/// lifetime, far past every gate's budget, should a child escape its kill.
pub(in crate::mootai_child) const HELD_CHILD: &str = r#"if [ -e "$0/started" ]; then echo $$ > "$0/pid-2"; next; /bin/cat "$0/ack2.bin"; exec /bin/sleep 30; fi; /usr/bin/touch "$0/started"; echo $$ > "$0/pid-1"; next; /bin/cat "$0/ack1.bin"; exec /bin/sleep 30"#;

pub(in crate::mootai_child) const HELD_EMERGENCY_RELEASE: Duration = Duration::from_secs(12);

pub(in crate::mootai_child) struct HeldStop {
    pub(in crate::mootai_child) mootai: MootAIModelChild,
    pub(in crate::mootai_child) root: PathBuf,
    pub(in crate::mootai_child) engaged: Arc<AtomicBool>,
    pub(in crate::mootai_child) tasks: Mutex<Vec<(Arc<AtomicBool>, std::thread::JoinHandle<()>)>>,
    pub(in crate::mootai_child) emergency: Option<std::thread::JoinHandle<()>>,
    pub(in crate::mootai_child) finished: Arc<(Mutex<bool>, Condvar)>,
    pub(in crate::mootai_child) emergency_fired: Arc<AtomicBool>,
    pub(in crate::mootai_child) _dir: tempfile::TempDir,
}

impl HeldStop {
    /// The fixture with its seams set, before any child starts.
    pub(in crate::mootai_child) fn new() -> Self { Self::with_child(HELD_CHILD, 2) }

    /// The fixture over `script`, whose replacement child answers the load of
    /// `q` as request `q_request_id`: request ids run on across children.
    pub(in crate::mootai_child) fn with_child(script: &str, q_request_id: u64) -> Self {
        let dir = scratch();
        let root = dir.path().to_path_buf();
        frames(&[ack(1, "p")], &root, "ack1.bin");
        frames(&[ack(q_request_id, "q")], &root, "ack2.bin");
        let mootai = child_with(script, &root, MootAIChildLimits::new(0, 0), None, None);
        mootai.set_graceful_exit(REAP_DEADLINE);
        let engaged = Arc::new(AtomicBool::new(true));
        let held = Arc::clone(&engaged);
        mootai.set_reap_hold(Arc::new(move || held.load(Ordering::Acquire)));
        let finished = Arc::new((Mutex::new(false), Condvar::new()));
        let emergency_fired = Arc::new(AtomicBool::new(false));
        let emergency = {
            let (finished, engaged, fired) = (finished.clone(), engaged.clone(), emergency_fired.clone());
            std::thread::spawn(move || {
                let (lock, changed) = &*finished;
                let (done, _) = changed.wait_timeout_while(lock.lock().unwrap(), HELD_EMERGENCY_RELEASE, |done| !*done).unwrap();
                if !*done {
                    fired.store(true, Ordering::Release);
                    engaged.store(false, Ordering::Release);
                }
            })
        };
        Self { mootai, root, engaged, tasks: Mutex::new(Vec::new()), emergency: Some(emergency),
            finished, emergency_fired, _dir: dir }
    }

    /// The fixture for a stop that is graceful (the owner's unload ends the
    /// child) or a watchdog kill (`watchdog_request` ends it). The watchdog
    /// child answers the load of `p` (request 1) and never answers its second
    /// frame (request 2), so its replacement answers the load of `q` as
    /// request 3; the graceful child's replacement answers it as request 2.
    pub(in crate::mootai_child) fn for_stop(graceful: bool) -> Self {
        if graceful { Self::with_child(HELD_CHILD, 2) } else { Self::with_child(WATCHDOG_CHILD, 3) }
    }

    /// Loads `p`, which starts the first child. The backend's unload is the stop.
    /// It returns after the child's answer, which follows its pid file, so
    /// `pid(1)` can be read at once.
    pub(in crate::mootai_child) fn load_p(&self) -> MootAIBackend {
        self.mootai.backend(&descriptor("p"), None).unwrap()
    }

    /// The pid the child with launch number `n` recorded.
    pub(in crate::mootai_child) fn pid(&self, n: u32) -> u32 {
        std::fs::read_to_string(self.root.join(format!("pid-{n}"))).unwrap().trim().parse().unwrap()
    }

    /// Owns the request until completion, including timeout and panic paths.
    pub(in crate::mootai_child) fn task<T: Send + 'static>(&self, run: impl FnOnce(MootAIModelChild, Arc<AtomicBool>) -> T + Send + 'static)
        -> std::sync::mpsc::Receiver<T> {
        let (sent, received) = std::sync::mpsc::channel();
        let child = self.mootai.clone();
        let cancelled = Arc::new(AtomicBool::new(false));
        let signal = cancelled.clone();
        let join = std::thread::spawn(move || { let _ = sent.send(run(child, signal)); });
        self.tasks.lock().unwrap().push((cancelled, join));
        received
    }

    /// Lets the held reap end at its next look.
    pub(in crate::mootai_child) fn release(&self) { self.engaged.store(false, Ordering::Release); }
}

impl Drop for HeldStop {
    fn drop(&mut self) {
        self.release();
        let tasks = self.tasks.get_mut().unwrap();
        for (cancelled, _) in tasks.iter() { cancelled.store(true, Ordering::Release); }
        for (_, join) in tasks.drain(..) {
            while !join.is_finished() {
                if let Some(process) = self.mootai.read(|st| st.child.as_ref().map(|running| Arc::clone(&running.process))) {
                    let _ = end_and_reap(&process);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = join.join();
        }
        let (lock, changed) = &*self.finished;
        *lock.lock().unwrap() = true;
        changed.notify_all();
        if let Some(join) = self.emergency.take() { join.join().unwrap(); }
        if !std::thread::panicking() {
            assert!(!self.emergency_fired.load(Ordering::Acquire), "the emergency reap release fired");
        }
    }
}

/// Starts `q` without detaching its requester: `stop` owns and joins the task.
pub(in crate::mootai_child) fn start_q(stop: &HeldStop) -> std::sync::mpsc::Receiver<Result<String, MootAIFailure>> {
    stop.task(|child, _| child.backend(&descriptor("q"), None).map(|backend| backend.package_id().to_string()))
}

/// A health frame to the child that `stop.load_p()` started, which never answers
/// it: the request's watchdog kills the child `timeout` after the frame is
/// sent. The child has already answered its load, so it is running and its pid
/// is on file before this clock starts, however long the shell took to start.
/// The loaded owner must stay alive for as long as the child's end is observed.
pub(in crate::mootai_child) fn watchdog_request(stop: &HeldStop, timeout: Duration) -> std::sync::mpsc::Receiver<Result<(), MootAIFailure>> {
    stop.task(move |child, cancelled| child.exchange(None, None, timeout, false,
        &|id| WorkerRequest { health: Some(HealthRequest {}), ..WorkerRequest::empty(id) }, &cancelled).map(|_| ()))
}

/// Whether `condition` holds within `limit`, polled every 10 ms.
pub(in crate::mootai_child) fn within(limit: Duration, condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if condition() { return true; }
        if Instant::now() >= deadline { return false; }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Ends the stop's child by unloading `owner` (its only package, so the child
/// stops), then starts `q` while the reap is held. Returns the start's answer
/// if it arrives within `SETTLE` of the stop; otherwise the timeout. The reap
/// stays held when this returns, and the hold blocks any start that waits on
/// it, so an answer within the bound is a refusal, not a wait for the reap.
pub(in crate::mootai_child) fn stop_then_start_q(stop: &HeldStop, owner: &mut MootAIBackend)
    -> Result<Result<String, MootAIFailure>, std::sync::mpsc::RecvTimeoutError> {
    let began = Instant::now();
    owner.unload();
    let started = start_q(&stop);
    started.recv_timeout((began + SETTLE).saturating_duration_since(Instant::now()))
}

/// The first child of the watchdog gates: it records its pid, answers the load
/// of `p` (request 1), reads the next frame (the watchdog request, `watchdog_request`)
/// and never answers it, so the request's watchdog kills it. A gate loads `p`
/// first (`HeldStop::load_p`), which returns only after the answer, so the pid
/// is on file and the child is running before the watchdog clock starts, however
/// late the shell was to start; without that order the watchdog could expire
/// before the shell had written its pid. The replacement answers the load of `q`
/// (request 3, `HeldStop::for_stop`).
pub(in crate::mootai_child) const WATCHDOG_CHILD: &str = r#"if [ -e "$0/started" ]; then echo $$ > "$0/pid-2"; next; /bin/cat "$0/ack2.bin"; exec /bin/sleep 30; fi; /usr/bin/touch "$0/started"; echo $$ > "$0/pid-1"; next; /bin/cat "$0/ack1.bin"; next; exec /bin/sleep 30"#;

/// The first child of the death gate: it answers the load of `p` and exits on
/// the next frame. The replacement answers the load of `q`.
pub(in crate::mootai_child) const DYING_CHILD: &str = r#"if [ -e "$0/started" ]; then echo $$ > "$0/pid-2"; next; /bin/cat "$0/ack2.bin"; exec /bin/sleep 30; fi; /usr/bin/touch "$0/started"; echo $$ > "$0/pid-1"; next; /bin/cat "$0/ack1.bin"; next; exit 0"#;
