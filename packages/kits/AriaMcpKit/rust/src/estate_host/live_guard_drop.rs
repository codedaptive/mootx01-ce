use std::sync::atomic::Ordering;

use super::live_guard::LiveGuard;

impl Drop for LiveGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}
