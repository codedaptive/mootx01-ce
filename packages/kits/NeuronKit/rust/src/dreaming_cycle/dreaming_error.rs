// dreaming_cycle/dreaming_error.rs
//
// The `DreamingError` enum.

/// Failures at the dreaming maintenance boundary. Provider diagnostics are
/// preserved in `OperationFailed`; a poisoned coordinator is a Rust-only error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DreamingError {
    /// The backing operation failed, with its diagnostic text.
    OperationFailed(String),
    /// The coordinator mutex cannot be acquired because it is poisoned.
    CoordinatorPoisoned,
}
