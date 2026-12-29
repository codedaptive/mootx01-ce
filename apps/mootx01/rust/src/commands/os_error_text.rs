//! commands/os_error_text.rs — the OS's text for an I/O error, as C's
//! `strerror` gives it. std formats an OS error as
//! `"{strerror text} (os error {N})"`; the Swift debt ledger
//! (`ConvergeDebtLedger.swift`) reports `strerror` alone, so its Rust twin drops
//! std's suffix to match it byte for byte.

use std::io;

/// `error`'s text without std's ` (os error N)` suffix; an error with no OS
/// code is its Display unchanged.
pub(crate) fn os_error_text(error: &io::Error) -> String {
    let text = error.to_string();
    match error.raw_os_error() {
        Some(code) => text.strip_suffix(&format!(" (os error {code})")).unwrap_or(&text).to_owned(),
        None => text,
    }
}

#[cfg(test)]
#[path = "os_error_text_tests.rs"]
mod tests;
