//! `io_error`: an io error as the export manifest's disk code reports it.

use crate::error::VaultKitError;
use std::io;

/// `AdapterError("<message>: <detail>")`, where the detail is the OS's strerror
/// text, as Swift appends `strerror(errno)`. Rust's io error text ends in
/// ` (os error N)`, which Swift's does not, so that suffix is dropped.
pub(crate) fn io_error(message: &str, error: &io::Error) -> VaultKitError {
    let text = error.to_string();
    let detail = error
        .raw_os_error()
        .and_then(|code| text.strip_suffix(&format!(" (os error {code})")))
        .unwrap_or(&text);
    VaultKitError::AdapterError(format!("{message}: {detail}"))
}
