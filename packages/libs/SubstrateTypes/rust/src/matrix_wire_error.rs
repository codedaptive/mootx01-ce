/// Validation failures shared by the four matrix wire readers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixWireError {
    /// The payload length does not match the matrix's declared wire size.
    LengthMismatch,
    /// A decoded key field, value, or lag bucket exceeds its supported range.
    FieldOutOfRange,
    /// A decoded key is less than the preceding key.
    UnsortedKeys,
    /// A decoded key equals the preceding key.
    DuplicateKey,
}

impl std::fmt::Display for MatrixWireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::LengthMismatch => "matrix wire length mismatch",
            Self::FieldOutOfRange => "matrix wire key field out of range",
            Self::UnsortedKeys => "matrix wire keys are not sorted",
            Self::DuplicateKey => "matrix wire contains a duplicate key",
        })
    }
}

impl std::error::Error for MatrixWireError {}
