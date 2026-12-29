use super::TunnelLifecycle;

impl TunnelLifecycle {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 3-bit slice. Raws 4–7 are undeclared and return
    /// `Withdrawn`, never `Active` (LOCUSKIT_SPEC § B-8c). Never fails and does not
    /// rewrite the stored bitmap.
    pub fn from_raw(v: i64) -> TunnelLifecycle {
        match v {
            0 => TunnelLifecycle::Active,
            1 => TunnelLifecycle::Proposed,
            2 => TunnelLifecycle::Superseded,
            3 => TunnelLifecycle::Withdrawn,
            // Fail closed (LOCUSKIT_SPEC § B-8c): `Withdrawn` is the declared case every
            // active-only reader already excludes, so an undeclared raw
            // cannot surface as an active tunnel nobody confirmed.
            _ => TunnelLifecycle::Withdrawn,
        }
    }
}
