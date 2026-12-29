//! `SetupWindow`: the gate's open setup window.
//!
//! No test file of its own: a plain record; open_setup_window_tests.rs and
//! set_verifier_tests.rs drive it through the gate.

use std::time::SystemTime;

/// The code is held here in memory only; the type has no Debug.
pub(super) struct SetupWindow {
    pub(super) code: String,
    pub(super) opened_at: SystemTime,
    pub(super) wrong_codes: u32,
}
