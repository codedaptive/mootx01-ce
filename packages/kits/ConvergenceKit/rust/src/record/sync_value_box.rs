use uuid::Uuid;
use super::fingerprint_wire::FingerprintWire;
use super::packed_hlc::PackedHLC;

/// One TypedValue case, encoded with a discriminator.
///
/// Serialize checks array depth and uses a serialization-only mirror for
/// the adjacent-tag JSON shape. Deserialize accepts maps, retains raw payload
/// text for exact-decimal timestamps, and checks depth before decoding children.
#[derive(Debug, Clone)]
pub enum SyncValueBox {
    Null,
    Bool(bool),
    Int(i64),
    Bitmap(i64),
    Float(f64),
    Text(String),
    Blob(Vec<u8>),
    Uuid(Uuid),
    /// Unix epoch seconds; serde accepts only integers in -2^53..=2^53.
    Timestamp(i64),
    Json(Vec<u8>),
    Hlc(PackedHLC),
    Fingerprint(FingerprintWire),
    Array(Vec<SyncValueBox>),
}

impl SyncValueBox {
    /// Returns the deepest array nesting level.
    ///
    /// Non-array values → 0. `Array([scalars])` → 1.
    /// `Array([Array([scalars])])` → 2. Etc.
    /// Used by the encode depth cap; decoding tracks depth before visiting children.
    pub fn array_nesting_depth(&self) -> u8 {
        match self {
            SyncValueBox::Array(items) => {
                let child_max = items.iter()
                    .map(|i| i.array_nesting_depth())
                    .max()
                    .unwrap_or(0);
                1u8.saturating_add(child_max)
            }
            _ => 0,
        }
    }
}
