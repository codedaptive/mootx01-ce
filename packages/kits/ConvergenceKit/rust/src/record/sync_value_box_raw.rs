use serde::Serialize;
use uuid::Uuid;
use super::fingerprint_wire::FingerprintWire;
use super::max_timestamp_seconds::MAX_TIMESTAMP_SECONDS;
use super::packed_hlc::PackedHLC;
use super::sync_value_box::SyncValueBox;

/// Serialization-only mirror preserving the adjacent-tag wire format.
///
/// The derived serializer fixes the field order and the payload-free null
/// shape. Decoding instead uses a map visitor with raw payloads, so timestamp
/// number text reaches the exact-decimal check without floating-point rounding.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", content = "payload", rename_all = "lowercase")]
pub(super) enum SyncValueBoxRaw {
    Null,
    Bool(bool),
    Int(i64),
    Bitmap(i64),
    Float(f64),
    Text(String),
    Blob(Vec<u8>),
    Uuid(Uuid),
    Timestamp(#[serde(serialize_with = "serialize_timestamp_seconds")] i64),
    Json(Vec<u8>),
    Hlc(PackedHLC),
    Fingerprint(FingerprintWire),
    Array(Vec<SyncValueBoxRaw>),
}

/// Encodes epoch seconds as an integer after enforcing the shared range.
fn serialize_timestamp_seconds<S: serde::Serializer>(
    value: &i64,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if value.unsigned_abs() > MAX_TIMESTAMP_SECONDS {
        return Err(serde::ser::Error::custom("timestamp seconds out of range"));
    }
    serializer.serialize_i64(*value)
}

impl From<SyncValueBox> for SyncValueBoxRaw {
    fn from(val: SyncValueBox) -> Self {
        match val {
            SyncValueBox::Null => SyncValueBoxRaw::Null,
            SyncValueBox::Bool(b) => SyncValueBoxRaw::Bool(b),
            SyncValueBox::Int(i) => SyncValueBoxRaw::Int(i),
            SyncValueBox::Bitmap(i) => SyncValueBoxRaw::Bitmap(i),
            SyncValueBox::Float(f) => SyncValueBoxRaw::Float(f),
            SyncValueBox::Text(s) => SyncValueBoxRaw::Text(s),
            SyncValueBox::Blob(b) => SyncValueBoxRaw::Blob(b),
            SyncValueBox::Uuid(u) => SyncValueBoxRaw::Uuid(u),
            SyncValueBox::Timestamp(t) => SyncValueBoxRaw::Timestamp(t),
            SyncValueBox::Json(b) => SyncValueBoxRaw::Json(b),
            SyncValueBox::Hlc(h) => SyncValueBoxRaw::Hlc(h),
            SyncValueBox::Fingerprint(f) => SyncValueBoxRaw::Fingerprint(f),
            SyncValueBox::Array(items) => {
                SyncValueBoxRaw::Array(items.into_iter().map(SyncValueBoxRaw::from).collect())
            }
        }
    }
}
