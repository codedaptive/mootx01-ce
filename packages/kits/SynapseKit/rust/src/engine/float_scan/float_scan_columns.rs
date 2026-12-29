//! `FLOAT_SCAN_COLUMNS`: the columns the float table scan reads.

/// Columns the scan reads from the `vectors` table: the key parts that decide
/// order and the payload it scores. Nothing else crosses the storage layer.
pub const FLOAT_SCAN_COLUMNS: [&str; 3] = ["item_id", "vector_index", "payload"];
