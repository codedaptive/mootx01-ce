// dataset_signatures/column_signature_preimage.rs — the tier-2 column signature
// preimage.

use persistence_kit::dataset_store::ColumnStats;
use persistence_kit::types::TypedValue;

use super::byte_helpers::{append_i64_be, append_length_prefixed_utf8, append_u32_be, append_u64_be};
use super::canonical_value_bytes;

/// Build the byte preimage for one tier-2 column signature.
///
/// Format (big-endian integers throughout):
///
///   `0x11`                      1 byte  — domain tag (column signature)
///   u32 BE name_len             4 bytes
///   name UTF-8                  name_len bytes
///   u32 BE type_len             4 bytes
///   type UTF-8                  type_len bytes
///   i64 BE count                8 bytes — ColumnStats.count
///   i64 BE distinct_count       8 bytes — ColumnStats.distinct_count
///   i64 BE null_count           8 bytes — ColumnStats.null_count
///   canonical_value_bytes(min)  variable
///   canonical_value_bytes(max)  variable
///   u32 BE top_k_actual         4 bytes — actual entries (≤ K=20)
///   for each top-K entry (sorted by canonical value bytes asc):
///     canonical_value_bytes     variable — the value
///     u64 BE occurrence_count   8 bytes — frequency in sampled_rows
pub fn column_signature_preimage(
    name: &str,
    data_type: &str,
    stats: &ColumnStats,
    top_k_values: &[(TypedValue, u64)],
) -> Vec<u8> {
    let mut out = Vec::new();
    // Domain tag: 0x11 distinguishes column from table (0x10) preimages.
    out.push(0x11);
    append_length_prefixed_utf8(&mut out, name);
    append_length_prefixed_utf8(&mut out, data_type);
    append_i64_be(&mut out, stats.count);
    append_i64_be(&mut out, stats.distinct_count);
    append_i64_be(&mut out, stats.null_count);
    out.extend_from_slice(&canonical_value_bytes(&stats.min));
    out.extend_from_slice(&canonical_value_bytes(&stats.max));
    // Sort top-K entries by canonical byte representation ascending for
    // determinism. Frequency order is discarded at this stage so the
    // preimage is stable regardless of hash-map or sort instability.
    let mut sorted_top_k: Vec<&(TypedValue, u64)> = top_k_values.iter().collect();
    sorted_top_k.sort_by(|a, b| {
        canonical_value_bytes(&a.0).cmp(&canonical_value_bytes(&b.0))
    });
    append_u32_be(&mut out, sorted_top_k.len() as u32);
    for (value, count) in sorted_top_k {
        out.extend_from_slice(&canonical_value_bytes(value));
        append_u64_be(&mut out, *count);
    }
    out
}
