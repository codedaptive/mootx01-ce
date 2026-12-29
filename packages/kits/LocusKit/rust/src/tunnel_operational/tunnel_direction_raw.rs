use super::TunnelDirection;

impl TunnelDirection {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from the low 3 bits. Returns `Directional` for
    /// unrecognised raw values (raws 4–7 reserved).
    pub fn from_raw(v: i64) -> TunnelDirection {
        match v {
            0 => TunnelDirection::Directional,
            1 => TunnelDirection::Bidirectional,
            2 => TunnelDirection::Symmetric,
            3 => TunnelDirection::Hub,
            _ => TunnelDirection::Directional,
        }
    }
}
