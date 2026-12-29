//! `SETUP_CODE_LENGTH`: the length of a setup code.

/// 10 characters of `SETUP_CODE_ALPHABET`, 5 bits each: 50 bits.
pub(super) const SETUP_CODE_LENGTH: usize = 10;

#[cfg(test)] #[path = "setup_code_length_tests.rs"] mod tests;
