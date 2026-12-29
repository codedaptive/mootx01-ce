//! `ReviewStateWriteError`: why writing the review sidecar failed. Its text is
//! in `review_state_write_error/display.rs`; it is a `std::error::Error` in
//! `review_state_write_error/error.rs`.

mod display;
mod error;

/// Why `review-state.json` was not written. Each endpoint answers it as an
/// unexpected failure, never as written (S-648).
#[derive(Debug)]
pub enum ReviewStateWriteError {
    /// The state did not encode as JSON.
    Encode(serde_json::Error),
    /// Writing the temp file or renaming it over the sidecar failed.
    Io(std::io::Error),
}

#[cfg(test)]
#[path = "review_state_write_error_tests.rs"]
mod tests;
