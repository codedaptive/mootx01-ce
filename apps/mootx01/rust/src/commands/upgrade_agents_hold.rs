//! commands/upgrade_agents_hold.rs — holds the resident daemon down while
//! `mootx01 upgrade` places its binary and converges, and restarts it once
//! afterwards. If the daemon will not stop, nothing is placed and it is
//! restarted, so the upgrade never swaps a binary under a running daemon.
//! The Swift port's `UpgradeAgentsHold` prints the same daemon lines; the
//! Rust upgrade places only `mootx01`, so this hold covers the daemon service
//! alone.

use super::stop_refused::StopRefused;

/// The hold: the daemon's service label, how to stop it, and how to restart
/// the services afterwards.
pub struct UpgradeAgentsHold {
    /// The service manager's name for the daemon, printed in the stop line.
    pub label: String,
    /// Stops the daemon; true when it is stopped.
    pub stop_daemon: Box<dyn Fn() -> bool>,
    /// Restarts the services.
    pub restart: Box<dyn Fn()>,
}

/// Calls `restart` when dropped, so the restart follows the body whether it
/// returns or panics.
struct RestartOnDrop<'a>(&'a dyn Fn());

impl Drop for RestartOnDrop<'_> {
    fn drop(&mut self) {
        (self.0)()
    }
}

impl UpgradeAgentsHold {
    /// Stop the daemon, run `body`, and restart exactly once. A refused stop
    /// restarts at once and returns `StopRefused` without running `body`;
    /// otherwise the restart follows `body` whether it returns or panics, and
    /// its value passes through unchanged.
    pub fn around<T>(&self, emit: &mut dyn FnMut(&str), body: impl FnOnce() -> T) -> Result<T, StopRefused> {
        emit("Stopping background services before placing binaries…");
        let stopped = (self.stop_daemon)();
        emit(&if stopped {
            format!("  ✓ resident daemon stopped ({})", self.label)
        } else {
            format!("  ✗ resident daemon would not stop ({})", self.label)
        });
        let _restart = RestartOnDrop(self.restart.as_ref());
        if !stopped {
            return Err(StopRefused { labels: vec![self.label.clone()] });
        }
        Ok(body())
    }
}

#[cfg(test)]
#[path = "upgrade_agents_hold_tests.rs"]
mod tests;
