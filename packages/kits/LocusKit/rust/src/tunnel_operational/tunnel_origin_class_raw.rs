use super::TunnelOriginClass;

impl TunnelOriginClass {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 3-bit slice. Returns `UserExplicit` for
    /// unrecognised raw values — surfacing an unknown future origin
    /// class as "user-asserted" makes the row look more load-bearing
    /// than it should, which is the failure mode we want.
    pub fn from_raw(v: i64) -> TunnelOriginClass {
        match v {
            0 => TunnelOriginClass::UserExplicit,
            1 => TunnelOriginClass::Derived,
            2 => TunnelOriginClass::Imported,
            3 => TunnelOriginClass::FederatedSync,
            4 => TunnelOriginClass::Migration,
            _ => TunnelOriginClass::UserExplicit,
        }
    }
}
