// dataset_signatures/table_signature_preimage.rs — the tier-1 table signature
// preimage.

use locus_kit::dataset_handle::DatasetColumnSummary;
use persistence_kit::types::{StorageRow, TypedValue};

use super::byte_helpers::{append_length_prefixed_utf8, append_u32_be};
use super::canonical_value_bytes;

/// Build the byte preimage for the tier-1 table signature.
///
/// Format (big-endian integers throughout):
///
///   `0x10`                      1 byte  — domain tag (table signature)
///   u32 BE column_count         4 bytes — number of declared columns
///   for each column (sorted by name ascending):
///     u32 BE name_len           4 bytes
///     name UTF-8                name_len bytes
///     u32 BE type_len           4 bytes
///     type UTF-8                type_len bytes
///   u32 BE sample_row_count     4 bytes — actual number of sampled rows
///   for each sampled row (in argument order):
///     u32 BE key_count          4 bytes
///     for each key (sorted ascending):
///       u32 BE key_len          4 bytes
///       key UTF-8               key_len bytes
///       canonical_value_bytes   variable
pub fn table_signature_preimage(
    columns: &[DatasetColumnSummary],
    sampled_rows: &[StorageRow],
) -> Vec<u8> {
    let mut out = Vec::new();
    // Domain tag: 0x10 distinguishes from Merkle preimages (0x00–0x03).
    out.push(0x10);
    // Column schema: sort by name ascending for determinism.
    let mut sorted_cols: Vec<&DatasetColumnSummary> = columns.iter().collect();
    sorted_cols.sort_by(|a, b| a.name.cmp(&b.name));
    append_u32_be(&mut out, sorted_cols.len() as u32);
    for col in &sorted_cols {
        append_length_prefixed_utf8(&mut out, &col.name);
        append_length_prefixed_utf8(&mut out, &col.data_type);
    }
    append_u32_be(&mut out, sampled_rows.len() as u32);
    for row in sampled_rows {
        let mut sorted_keys: Vec<&str> = row.values.keys().map(|s| s.as_str()).collect();
        sorted_keys.sort();
        append_u32_be(&mut out, sorted_keys.len() as u32);
        for key in sorted_keys {
            append_length_prefixed_utf8(&mut out, key);
            let value = row.values.get(key).unwrap_or(&TypedValue::Null);
            out.extend_from_slice(&canonical_value_bytes(value));
        }
    }
    out
}
