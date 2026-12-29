//! `impl Drop for Stress`: kill the stress process.

use super::stress::Stress;

impl Drop for Stress {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
