//! Hot-tier admission: the sensitivity gate and the byte estimate the budget uses.

use crate::cache_config::EstateCacheConfig;
use crate::types::{StorageRow, TypedValue};

/// Returns `true` when `row` is eligible for the hot tier.
///
/// Sensitivity is encoded in the `provenance` bitmap at bits 30–35 (6-bit
/// field, scale-gapped per cookbook §2.5 v0.6). The gate converts the raw
/// field value to an ordinal (0–3) and compares it against the config
/// threshold, which is also expressed as an ordinal.
///
///   - Column absent              → admit
///   - ordinal > threshold        → reject
///   - ordinal == 3 (Secret)      → reject always regardless of threshold
///   - Unrecognised bit pattern   → reject (fail closed)
///   - Unparseable value          → reject (fail closed)
pub(super) fn is_admissible(row: &StorageRow, config: &EstateCacheConfig) -> bool {
    match row.get("provenance") {
        None => true,
        Some(TypedValue::Int(raw)) | Some(TypedValue::Bitmap(raw)) => {
            // Sensitivity at capture lives in bits 30–35 of the provenance bitmap
            // (6-bit field, scale-gapped: 0/16/32/48 per cookbook §2.5 v0.6).
            let raw_field = ((raw >> 30) & 0x3F) as i32;
            let ordinal = match raw_field {
                0  => 0,  // Normal
                16 => 1,  // Elevated
                32 => 2,  // Restricted
                48 => 3,  // Secret
                _  => return false, // Unrecognised bit pattern → fail closed
            };
            // Hard Secret exclusion is defence-in-depth: threshold is already
            // clamped to ≤2 by EstateCacheConfig, but the guard is correct
            // even if that clamp were bypassed.
            if ordinal == 3 {
                return false;
            }
            ordinal <= config.sensitivity_threshold
        }
        Some(_) => false, // unparseable → fail closed
    }
}

/// Conservative byte estimate for one `StorageRow`. Used for eviction
/// decisions only; intentional over-estimation is safe.
pub(super) fn estimated_bytes(row: &StorageRow) -> usize {
    let mut size: usize = 64; // per-entry overhead
    for (key, value) in &row.values {
        size += key.len() + 8;
        size += estimated_value_bytes(value);
    }
    size
}

fn estimated_value_bytes(value: &TypedValue) -> usize {
    match value {
        TypedValue::Null => 8,
        TypedValue::Bool(_) => 8,
        TypedValue::Int(_) | TypedValue::Bitmap(_) | TypedValue::Float(_) => 16,
        TypedValue::Text(s) => s.len() + 16,
        TypedValue::Blob(b) => b.len() + 16,
        TypedValue::Uuid(_) => 24,
        TypedValue::Timestamp(_) => 24,
        TypedValue::Json(b) => b.len() + 16,
        TypedValue::Hlc(_) => 24,
        TypedValue::Fingerprint(_) => 40,
        TypedValue::Array(arr) => arr
            .iter()
            .fold(16, |acc, v| acc + estimated_value_bytes(v)),
    }
}
