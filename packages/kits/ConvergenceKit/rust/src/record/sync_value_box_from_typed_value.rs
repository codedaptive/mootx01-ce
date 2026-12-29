use persistence_kit::TypedValue;
use super::fingerprint_wire::FingerprintWire;
use super::packed_hlc::PackedHLC;
use super::sync_value_box::SyncValueBox;

impl From<TypedValue> for SyncValueBox {
    fn from(v: TypedValue) -> Self {
        match v {
            TypedValue::Null => SyncValueBox::Null,
            TypedValue::Bool(b) => SyncValueBox::Bool(b),
            TypedValue::Int(i) => SyncValueBox::Int(i),
            TypedValue::Bitmap(i) => SyncValueBox::Bitmap(i),
            TypedValue::Float(f) => SyncValueBox::Float(f),
            TypedValue::Text(s) => SyncValueBox::Text(s),
            TypedValue::Blob(b) => SyncValueBox::Blob(b),
            TypedValue::Uuid(u) => SyncValueBox::Uuid(u),
            // Storage uses milliseconds; integer division truncates toward zero.
            TypedValue::Timestamp(t) => SyncValueBox::Timestamp(t / 1000),
            TypedValue::Json(b) => SyncValueBox::Json(b),
            TypedValue::Hlc(h) => SyncValueBox::Hlc(PackedHLC::from(h)),
            TypedValue::Fingerprint(f) => SyncValueBox::Fingerprint(FingerprintWire::from(f)),
            TypedValue::Array(arr) => {
                SyncValueBox::Array(arr.into_iter().map(SyncValueBox::from).collect())
            }
        }
    }
}
