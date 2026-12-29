use super::*;

impl KGAssertionKind {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 3-bit slice. Returns `Asserted` for unrecognised
    /// raw values (raws 4–7 reserved).
    pub fn from_raw(v: i64) -> KGAssertionKind {
        match v {
            0 => KGAssertionKind::Asserted,
            1 => KGAssertionKind::Inferred,
            2 => KGAssertionKind::Hypothesized,
            3 => KGAssertionKind::Contradicted,
            _ => KGAssertionKind::Asserted,
        }
    }
}
