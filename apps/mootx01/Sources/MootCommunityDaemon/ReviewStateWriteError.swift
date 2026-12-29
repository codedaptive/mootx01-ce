// ReviewStateWriteError.swift
//
// Why writing the review sidecar (review-state.json) failed. Each review
// endpoint answers it as an unexpected failure, never as written (S-648).
// Twin of Rust `community::review::ReviewStateWriteError`.

/// Why `review-state.json` was not written.
enum ReviewStateWriteError: Error, Equatable {
    /// The state did not encode as JSON; carries the encoder's message.
    case encode(String)
    /// Writing the file failed; carries the file system's message.
    case io(String)
}
