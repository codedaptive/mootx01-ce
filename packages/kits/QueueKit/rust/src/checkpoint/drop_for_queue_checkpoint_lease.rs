// impl Drop for QueueCheckpointLease: stop the heartbeat thread and wait for it to release the lease.

use super::QueueCheckpointLease;

impl Drop for QueueCheckpointLease {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
