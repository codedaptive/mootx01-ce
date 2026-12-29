// matrix/matrix/matrix_tier/decode_value_repr.rs — decodes a T coordinate's
// value_repr string back to an audit value.

use crate::audit::UnifiedAuditValue;

/// Decode a `TemporalFieldCoord.value_repr` string back to a
/// `UnifiedAuditValue`.
///
/// Encoding (applied in `rebuild_temporal`):
///   "bitmap:{v}"    → Bitmap(v)
///   "string:{s}"    → StringValue(s)
///   "integer:{v}"   → Integer(v)
///   "bytes:{count}" → Bytes([]) (content not round-tripped; only field
///                     identity matters for T-matrix keying)
///   "null"          → Null
///   anything else   → StringValue(repr) (safe fallback)
pub(super) fn decode_value_repr(repr: &str) -> UnifiedAuditValue {
    if repr == "null" {
        return UnifiedAuditValue::Null;
    }
    if let Some(rest) = repr.strip_prefix("bitmap:") {
        if let Ok(v) = rest.parse::<u64>() {
            return UnifiedAuditValue::Bitmap(v);
        }
    }
    if let Some(rest) = repr.strip_prefix("integer:") {
        if let Ok(v) = rest.parse::<i64>() {
            return UnifiedAuditValue::Integer(v);
        }
    }
    if repr.starts_with("bytes:") {
        // Bytes content is not round-tripped; only the field identity
        // matters for T-matrix keying.
        return UnifiedAuditValue::Bytes(vec![]);
    }
    if let Some(rest) = repr.strip_prefix("string:") {
        return UnifiedAuditValue::StringValue(rest.to_string());
    }
    // Safe fallback: treat unknown reprs as string values.
    UnifiedAuditValue::StringValue(repr.to_string())
}
