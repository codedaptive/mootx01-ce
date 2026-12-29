use persistence_kit::TypedValue;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use crate::types::{SyncError, SyncResult};
use super::max_timestamp_seconds::MAX_TIMESTAMP_SECONDS;
use super::sync_value_box::SyncValueBox;

impl TryFrom<SyncValueBox> for TypedValue {
    type Error = SyncError;

    /// Convert wire seconds to storage milliseconds, refusing any timestamp
    /// outside the wire's inclusive +/-2^53-second range, including in arrays.
    fn try_from(b: SyncValueBox) -> SyncResult<Self> {
        Ok(match b {
            SyncValueBox::Null => TypedValue::Null,
            SyncValueBox::Bool(b) => TypedValue::Bool(b),
            SyncValueBox::Int(i) => TypedValue::Int(i),
            SyncValueBox::Bitmap(i) => TypedValue::Bitmap(i),
            SyncValueBox::Float(f) => TypedValue::Float(f),
            SyncValueBox::Text(s) => TypedValue::Text(s),
            SyncValueBox::Blob(b) => TypedValue::Blob(b),
            SyncValueBox::Uuid(u) => TypedValue::Uuid(u),
            SyncValueBox::Timestamp(t) => {
                if t.unsigned_abs() > MAX_TIMESTAMP_SECONDS {
                    return Err(SyncError::DecodingFailure {
                        detail: "timestamp seconds out of range".to_string(),
                    });
                }
                // The wire bound is stricter than overflow checking: every
                // accepted magnitude times 1000 fits in i64, even at +/-2^53.
                TypedValue::Timestamp(t * 1000)
            },
            SyncValueBox::Json(b) => TypedValue::Json(b),
            SyncValueBox::Hlc(h) => TypedValue::Hlc(HLC::from(h)),
            SyncValueBox::Fingerprint(w) => TypedValue::Fingerprint(Fingerprint256::from(w)),
            SyncValueBox::Array(arr) => {
                TypedValue::Array(arr.into_iter().map(TypedValue::try_from).collect::<SyncResult<_>>()?)
            }
        })
    }
}
