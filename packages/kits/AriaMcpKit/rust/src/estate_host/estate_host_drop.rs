use super::host_state::HostState;
use super::EstateHost;

impl Drop for EstateHost {
    /// A host dropped while running is stopped and joined, so no thread
    /// outlives it. While the thread is unwinding from a panic only the stop
    /// signal is latched: joining there could wait on a thread that needs a
    /// lock the panicking thread still holds, and a second panic would abort
    /// the process.
    fn drop(&mut self) {
        if self.state != HostState::Running {
            return;
        }
        if std::thread::panicking() {
            self.halt.stop();
            return;
        }
        let _ = self.stop();
    }
}
