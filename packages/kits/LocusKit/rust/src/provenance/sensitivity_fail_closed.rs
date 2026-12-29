use super::Sensitivity;

impl Sensitivity {
    /// Fail-closed decode of the 6-bit sensitivity raw (provenance bits
    /// 30-35); callers holding the whole provenance word use
    /// `from_provenance_fail_closed`. Declared raws (0, 16, 32, 48) decode to
    /// themselves; every undeclared raw, including the
    /// scale-gapped intermediates (1–15, 17–31, 33–47, 49 and above) and
    /// negatives, decodes to `Sensitivity::Secret`. This is the decode for
    /// access and visibility gates, distinct from the neutral `from_raw`, which
    /// maps undeclared raws to `Normal`. The decode admits or refuses nothing
    /// itself: callers decide admission from the decoded tier. Swift twin:
    /// `Sensitivity.failClosed(raw:)`.
    pub fn from_raw_fail_closed(v: i64) -> Sensitivity {
        match v {
            0 => Sensitivity::Normal,
            16 => Sensitivity::Elevated,
            32 => Sensitivity::Restricted,
            48 => Sensitivity::Secret,
            // Any raw value not matching a defined case fails closed to Secret.
            // Normal would let an undeclared row through any access gate that
            // uses this decode.
            _ => Sensitivity::Secret,
        }
    }
}
