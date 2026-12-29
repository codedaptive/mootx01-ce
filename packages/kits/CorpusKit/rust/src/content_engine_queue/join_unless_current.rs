// join_unless_current.rs: `join_unless_current`, joining a drain worker unless the caller is it.

use super::*;

/// Join a drain worker unless the caller IS that worker. `Drop` can run on
/// the worker thread: the pass's upgraded handle may be the engine's last
/// owner, so releasing it at the end of the pass tears the queue down from
/// inside the loop. A thread cannot join itself; that worker has already
/// released the queue at the end of that pass, and it observes the stop flag
/// on its next pass and exits on its own.
pub(crate) fn join_unless_current(worker: JoinHandle<()>) {
    if worker.thread().id() != std::thread::current().id() {
        let _ = worker.join();
    }
}
