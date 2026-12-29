// hydration/synthetic_audit_value_codec.rs — the `(kind, payload)` codec for a synthetic audit event's
// bitmap slots.

use crate::audit::UnifiedAuditValue;
/// Encodes a `UnifiedAuditValue` into the `(kind, payload)` i64 pair carried
/// in a synthetic (grant-lifecycle / sensitivity-unlock) audit event's
/// bitmap slot, and decodes it back. `.null` -> `(0, 0)`, `.bitmap(v)` ->
/// `(1, v as i64)`, `.integer(v)` -> `(2, v)`. Only these three cases are
/// ever constructed by a synthetic append call site (grant active-bit
/// transitions and sensitivity expiry epoch-ms timestamps); `StringValue`/
/// `Bytes` cannot fit an i64 slot and degrade to `.null` on encode.
pub(crate) struct SyntheticAuditValueCodec;

impl SyntheticAuditValueCodec {
    pub(crate) fn encode(value: &UnifiedAuditValue) -> (i64, i64) {
        match value {
            UnifiedAuditValue::Null => (0, 0),
            UnifiedAuditValue::Bitmap(v) => (1, *v as i64),
            UnifiedAuditValue::Integer(v) => (2, *v),
            UnifiedAuditValue::StringValue(_) | UnifiedAuditValue::Bytes(_) => {
                debug_assert!(
                    false,
                    "SyntheticAuditValueCodec: StringValue/Bytes cannot be encoded into a synthetic audit event's i64 slot"
                );
                (0, 0)
            }
        }
    }

    pub(crate) fn decode(kind: i64, payload: i64) -> UnifiedAuditValue {
        match kind {
            1 => UnifiedAuditValue::Bitmap(payload as u64),
            2 => UnifiedAuditValue::Integer(payload),
            _ => UnifiedAuditValue::Null,
        }
    }
}
