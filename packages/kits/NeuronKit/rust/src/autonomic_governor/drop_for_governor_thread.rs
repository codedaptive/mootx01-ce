// autonomic_governor/drop_for_governor_thread.rs
//
// `Drop` for `GovernorThread`.

use super::GovernorThread;

impl Drop for GovernorThread {
    /// Signals stop without joining. The thread exits on its own after its current tick.
    fn drop(&mut self) {
        self.stop.stop();
    }
}
