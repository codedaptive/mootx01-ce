/// Errors for SnapshotId construction from external input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotIdError {
    /// The input was not a 36-byte ASCII 8-4-4-4-12 UUID; carries the original text.
    InvalidUUID(String),
}
