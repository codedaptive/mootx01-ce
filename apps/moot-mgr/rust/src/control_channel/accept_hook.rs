//! `ControlChannel::set_accept_hook`: the test-only seam on the accept thread.

use std::sync::Arc;

use super::ControlChannel;

/// Test-only seam on the accept thread. Only the Unix test installs a hook, so the setter is
/// compiled for Unix test builds alone.
#[cfg(all(test, unix))]
impl ControlChannel {
    /// Install the hook that `start` hands to the accept thread. Call before `start`: `start`
    /// reads the slot once, so a hook installed after it is not seen by the running thread.
    pub(crate) fn set_accept_hook(&self, hook: Arc<dyn Fn() + Send + Sync>) {
        *self.accept_hook.lock().unwrap() = Some(hook);
    }
}
