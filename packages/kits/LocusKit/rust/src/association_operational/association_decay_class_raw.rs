use super::AssociationDecayClass;

impl AssociationDecayClass {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 6-bit slice. Returns `Pinned` for unrecognised raw
    /// values, including the intentionally-gapped scale sentinels.
    pub fn from_raw(v: i64) -> AssociationDecayClass {
        match v {
            0 => AssociationDecayClass::Pinned,
            16 => AssociationDecayClass::Slow,
            32 => AssociationDecayClass::Normal,
            48 => AssociationDecayClass::Fast,
            _ => AssociationDecayClass::Pinned,
        }
    }
}
