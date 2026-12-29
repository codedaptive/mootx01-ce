// codechi:test rit
use super::super::*;

/// Keys table, column for column. Must stay identical to the other port's declaration.
/// Columns:
/// key_id (TEXT PK), algorithm (TEXT), wrapped (BLOB), created_at (TIMESTAMP),
/// ext (JSON nullable, forward-compat slot).
/// No generated columns, no bitmap columns — a plain registry. Dates are
/// TEXT ISO8601 (Timestamp type, fleet date-storage rule). `wrapped` is BLOB
/// so raw key bytes survive a round-trip without encoding.
#[test]
fn keys_table_shape_matches_swift() {
    let s = schema();
    let k = s.tables.iter().find(|t| t.name == "keys").unwrap();
    // Primary key is the stable key identifier
    assert_eq!(k.primary_key, vec!["key_id".to_string()]);
    // Exactly five columns. Must stay identical to the other port's declaration, in order.
    // Columns:
    // key_id, algorithm, wrapped, created_at, ext.
    let names: Vec<&str> = k.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["key_id", "algorithm", "wrapped", "created_at", "ext"]);
    // Column types: TEXT, TEXT, BLOB, Timestamp, Json
    use persistence_kit::types::ColumnType;
    assert_eq!(k.columns[0].column_type, ColumnType::Text);
    assert_eq!(k.columns[1].column_type, ColumnType::Text);
    assert_eq!(k.columns[2].column_type, ColumnType::Blob);
    assert_eq!(k.columns[3].column_type, ColumnType::Timestamp);
    // ext is the nullable JSON forward-compat slot.
    assert_eq!(k.columns[4].column_type, ColumnType::Json);
    assert!(k.columns[4].nullable, "keys.ext must be nullable");
    // No row-level boolean flags, no bitmaps — the registry is opaque;
    // encryption state lives in drawers.keyID (NULL = plaintext, else encrypted).
    for col in &k.columns {
        assert!(
            col.column_type != ColumnType::Bitmap,
            "keys table must not carry a bitmap column"
        );
        assert!(
            col.column_type != ColumnType::Bool,
            "keys table must not carry a Bool stored column"
        );
    }
    // No generated columns — the query path is key_id only
    assert!(k.generated_columns.is_empty());
    // Not append-only: keys can be rotated (replaced by a new key_id row)
    assert!(!k.append_only);
}
