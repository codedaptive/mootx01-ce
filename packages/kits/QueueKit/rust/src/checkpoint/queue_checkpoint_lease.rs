// QueueCheckpointLease: a held checkpoint drain lease and its heartbeat thread.

pub struct QueueCheckpointLease {
    pub(super) stop: Option<std::sync::mpsc::Sender<()>>,
    pub(super) thread: Option<std::thread::JoinHandle<()>>,
}
