use super::Sensitivity;

impl Sensitivity {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `Sensitivity::Normal` for
    /// unrecognised raw values, matching the estate-level default. For access
    /// and visibility gates, see `from_raw_fail_closed`.
    pub fn from_raw(v: i64) -> Sensitivity {
        match v {
            0 => Sensitivity::Normal,
            16 => Sensitivity::Elevated,
            32 => Sensitivity::Restricted,
            48 => Sensitivity::Secret,
            _ => Sensitivity::Normal,
        }
    }
}
