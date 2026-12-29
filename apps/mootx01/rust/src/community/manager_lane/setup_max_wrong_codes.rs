//! `SETUP_MAX_WRONG_CODES`: the wrong codes a setup window takes.

/// The 5th wrong code presented to a window closes it.
pub(super) const SETUP_MAX_WRONG_CODES: u32 = 5;

#[cfg(test)] #[path = "setup_max_wrong_codes_tests.rs"] mod tests;
