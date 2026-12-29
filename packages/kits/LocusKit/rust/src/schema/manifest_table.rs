use super::*;

// ---------------------------------------------------------------------------
// manifest
// ---------------------------------------------------------------------------

pub(super) fn manifest_table() -> TableDeclaration {
    TableDeclaration {
        name: "manifest".to_string(),
        columns: vec![
            ColumnDeclaration::text("key"),
            ColumnDeclaration::text("value"),
        ],
        primary_key: vec!["key".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
