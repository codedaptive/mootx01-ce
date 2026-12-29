//! `normalize_password`: SCRAM's `Normalize(password)`.

use unicode_normalization::UnicodeNormalization;

/// The password's Unicode NFC form as UTF-8, as Swift's
/// `precomposedStringWithCanonicalMapping` gives it.
pub(super) fn normalize_password(password: &str) -> Vec<u8> {
    password.nfc().collect::<String>().into_bytes()
}

#[cfg(test)] #[path = "normalize_password_tests.rs"] mod tests;
