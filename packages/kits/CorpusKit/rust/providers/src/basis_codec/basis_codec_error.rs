// MARK: - Error

/// Structured errors for basis (de)serialization. Returned instead of a
/// panic so a truncated, mistyped, or future-versioned blob fails loud and
/// recoverably (the open path surfaces this to the caller).
#[derive(Debug, PartialEq, Eq)]
pub enum BasisCodecError {
    /// The blob ended before a required field could be fully read.
    /// Payload is a human-readable description of what was being read.
    Truncated(String),

    /// The 4-byte magic header did not match the expected provider tag.
    /// Payload describes expected vs. actual.
    MagicMismatch(String),

    /// The format-version byte names a version this build cannot decode.
    /// Payload reports the version seen and the version expected.
    UnsupportedVersion(String),

    /// A length-prefixed string was not valid UTF-8.
    InvalidUtf8(String),
}
