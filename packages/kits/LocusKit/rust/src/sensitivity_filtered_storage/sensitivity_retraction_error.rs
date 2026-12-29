use super::*;

/// A retraction scan stopped after lowering the ceiling; prior delivery stands.
#[derive(Debug, Clone, PartialEq)]
pub enum SensitivityRetractionError {
    /// An above-ceiling row has neither a UUID nor a non-empty text id.
    MissingRowIdentifier { table: String },
    /// No drawers output accepted the tombstone after a subscription existed.
    StreamTerminated { table: String, row_key: Uuid },
    /// The base row store could not scan a requested table.
    Storage(StorageError),
}
