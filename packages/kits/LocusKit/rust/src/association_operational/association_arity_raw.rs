use super::AssociationArity;

impl AssociationArity {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 2-bit slice. Returns `Binary` for unrecognised raw
    /// values (raws 2–3 reserved).
    pub fn from_raw(v: i64) -> AssociationArity {
        match v {
            0 => AssociationArity::Binary,
            1 => AssociationArity::NAry,
            _ => AssociationArity::Binary,
        }
    }
}
