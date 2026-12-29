//! TableInventory: one table's live row count and deterministic content fold.

/// Inventory of one table: its live row count and deterministic content fold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableInventory {
    pub table: String,
    pub row_count: usize,
    /// Order-independent FNV-1a 64 fold over canonical row encodings,
    /// lowercase hex. Two captures are equal iff the table holds the
    /// same multiset of rows (up to FNV collision odds).
    pub content_fold: String,
}
