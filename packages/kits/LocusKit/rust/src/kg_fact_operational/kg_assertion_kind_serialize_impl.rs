use super::*;

/// The JSON form is the raw integer, so the stored canonical fact payload matches the
/// Swift wire format. Decoding is strict: a raw value outside 0..3 is an error, unlike
/// the bitmap reader's `Asserted` fallback.
impl serde::Serialize for KGAssertionKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.raw_value())
    }
}
