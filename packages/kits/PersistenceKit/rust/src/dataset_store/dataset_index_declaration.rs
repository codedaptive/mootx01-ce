//! `DatasetIndexDeclaration`: one single-column secondary index on a dataset table.

/// Single-column secondary index for a dataset table.
///
/// Composite indexes are out of scope for v1 (spec §1 Non-goals).
/// The index name is generated: `dsi_<uuid-no-hyphens>_<column>`.
/// The column name is user-supplied and validated before DDL is emitted.
#[derive(Debug, Clone)]
pub struct DatasetIndexDeclaration {
    /// Column to index. User-supplied; validated before DDL.
    pub column: String,

    /// Whether the index enforces uniqueness on the indexed column.
    pub unique: bool,
}
