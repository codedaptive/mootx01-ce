use super::*;

// ---------------------------------------------------------------------------
// erasure_ledger (node-tree integrity, NT-L4)
// ---------------------------------------------------------------------------

/// Append-only ledger recording THAT a drawer was erased.
/// Must stay identical to the other port's declaration.
pub(super) fn erasure_ledger_table() -> TableDeclaration {
    TableDeclaration {
        name: "erasure_ledger".to_string(),
        columns: vec![
            ColumnDeclaration::text("drawer_id"),
            ColumnDeclaration::hlc("erased_hlc"),
        ],
        primary_key: vec!["drawer_id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: true,
        hashable: false,
    }
}
