use super::Confidence;

impl Confidence {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `Confidence::Null` for unrecognised
    /// raw values (including the scale gaps between cookbook §2.5 raws
    /// 0/16/32/48/56).
    pub fn from_raw(v: i64) -> Confidence {
        match v {
            0 => Confidence::Null,
            16 => Confidence::Low,
            32 => Confidence::Medium,
            48 => Confidence::High,
            56 => Confidence::Verified,
            _ => Confidence::Null,
        }
    }
}
