//! `SETUP_CODE_ALPHABET`: the characters of a setup code.

/// Crockford base32 (no I, L, O or U), 32 characters, so one random byte
/// maps to a character as `byte % 32` with no bias (32 divides 256).
pub(super) const SETUP_CODE_ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

#[cfg(test)] #[path = "setup_code_alphabet_tests.rs"] mod tests;
