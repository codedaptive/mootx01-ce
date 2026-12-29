use super::Trust;

impl Trust {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `Trust::Ambient` for every undeclared
    /// raw: raws 7–63, values above 63 and negatives. Declared raws decode to
    /// themselves. Verbatim is not the fallback, although it is the neutral
    /// baseline for unqualified content as filed. The `Trustworthy` filter reads
    /// the raw field and refuses every raw at or above 4, so it refuses an
    /// undeclared row either way; `Ambient` makes the typed decoder agree with
    /// that refusal instead of reading the row as `Verbatim`.
    pub fn from_raw(v: i64) -> Trust {
        match v {
            0 => Trust::Verbatim,
            1 => Trust::Observed,
            2 => Trust::Imported,
            3 => Trust::Canonical,
            4 => Trust::Derived,
            5 => Trust::Proposed,
            6 => Trust::Ambient,
            // Raw values 7–63 and any other value fail closed to Ambient.
            _ => Trust::Ambient,
        }
    }
}
