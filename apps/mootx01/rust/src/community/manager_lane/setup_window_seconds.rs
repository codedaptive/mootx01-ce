//! `SETUP_WINDOW_SECONDS`: how long a setup window stays open.

/// The window closes 300 seconds after it opens, and a successful set closes
/// it at once: each window admits one password set.
pub(super) const SETUP_WINDOW_SECONDS: u64 = 300;

#[cfg(test)] #[path = "setup_window_seconds_tests.rs"] mod tests;
