//! `column_type_label`: the `data_type` label of a column type, byte-identical to Swift.

use persistence_kit::types::ColumnType;

/// Map a ColumnType to the data_type label string stored in DatasetColumnSummary.
///
/// CRITICAL: these strings must be byte-identical to what Swift produces via
/// `$0.type.rawValue.uppercased()`. Swift's ColumnType enum uses the case name
/// as rawValue (no explicit association), and all case names are lowercase:
///   ColumnType.int.rawValue   = "int"   → uppercased → "INT"
///   ColumnType.float.rawValue = "float" → uppercased → "FLOAT"
///   ColumnType.text.rawValue  = "text"  → uppercased → "TEXT"
///   ColumnType.bool.rawValue  = "bool"  → uppercased → "BOOL"
///
/// The data_type string is embedded in the signature preimage,
/// so divergence between Rust and Swift would produce mismatched signatures.
pub(super) fn column_type_label(col_type: ColumnType) -> String {
    match col_type {
        ColumnType::Int => "INT".to_string(),
        ColumnType::Float => "FLOAT".to_string(),
        ColumnType::Text => "TEXT".to_string(),
        ColumnType::Bool => "BOOL".to_string(),
        ColumnType::Uuid => "UUID".to_string(),
        ColumnType::Bitmap => "BITMAP".to_string(),
        ColumnType::Timestamp => "TIMESTAMP".to_string(),
        ColumnType::Blob => "BLOB".to_string(),
        ColumnType::Json => "JSON".to_string(),
        ColumnType::Hlc => "HLC".to_string(),
        ColumnType::Fingerprint => "FINGERPRINT".to_string(),
    }
}
