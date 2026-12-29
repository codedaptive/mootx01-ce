//! `ModeSessionState`'s constructor and `Default`, both at the spec defaults.

use std::sync::Mutex;

use super::{ModeSessionState, ModeSessionStateInner};

impl ModeSessionState {
    /// Construct with spec defaults (sticky_enabled = true, coaching_calls_x = 25).
    pub fn new() -> Self {
        ModeSessionState {
            inner: Mutex::new(ModeSessionStateInner::new()),
        }
    }
}

impl Default for ModeSessionState {
    fn default() -> Self {
        Self::new()
    }
}
