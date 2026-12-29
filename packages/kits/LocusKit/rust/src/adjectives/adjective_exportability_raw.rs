use super::AdjectiveExportability;

impl AdjectiveExportability {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `AdjectiveExportability::Private` for
    /// unrecognised raw values — defaulting to non-exportable is the safe
    /// fallback for an unknown encoding.
    pub fn from_raw(v: i64) -> AdjectiveExportability {
        match v {
            0 => AdjectiveExportability::Private,
            32 => AdjectiveExportability::Public,
            // Any raw value not matching a defined case falls back to Private
            // (non-exportable is the safe default).
            _ => AdjectiveExportability::Private,
        }
    }
}
