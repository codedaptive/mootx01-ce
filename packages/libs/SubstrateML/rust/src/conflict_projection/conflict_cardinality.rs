//! `ConflictCardinality`: a dimension rule's cardinality.

// ---------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictCardinality {
    Single,
    Set,
    Bag,
    Unknown,
}
