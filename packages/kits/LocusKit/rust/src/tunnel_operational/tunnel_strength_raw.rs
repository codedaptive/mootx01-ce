use super::TunnelStrength;

impl TunnelStrength {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    pub fn from_raw(v: i64) -> TunnelStrength {
        match v {
            0 => TunnelStrength::Weak,
            2 => TunnelStrength::Normal,
            4 => TunnelStrength::Strong,
            6 => TunnelStrength::LoadBearing,
            _ => TunnelStrength::Weak,
        }
    }
}
