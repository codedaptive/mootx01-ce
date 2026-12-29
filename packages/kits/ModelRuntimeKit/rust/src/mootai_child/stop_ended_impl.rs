use std::process::Child;
use std::sync::{Arc, Mutex, Weak};
use super::{ReapPolicy, Shared, StopEnded};

impl StopEnded {
    /// The guard of the stop of `process` (pid `process_id`).
    pub(super) fn new(shared: Weak<Shared>, process: Arc<Mutex<Child>>, process_id: u32, policy: ReapPolicy) -> Self {
        Self { shared, process, process_id, policy, signalled: false, reap_deadline: None, reaped: false }
    }
}
