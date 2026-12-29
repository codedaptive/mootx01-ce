use std::process::Child;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use crate::protocol::WorkerRequest;

pub(super) struct Running {
    pub(super) serial: u64,
    pub(super) process: Arc<Mutex<Child>>,
    /// The child's pid, read once at the spawn so that a stop never has to take
    /// the `Child` mutex to name the child it refuses starts for.
    pub(super) process_id: u32,
    /// Frames for the writer thread; dropping it closes the child's stdin.
    pub(super) requests: Sender<WorkerRequest>,
    pub(super) answers: u64,
}
