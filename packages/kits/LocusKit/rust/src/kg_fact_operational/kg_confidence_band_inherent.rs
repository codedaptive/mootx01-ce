use super::*;

impl KGConfidenceBand {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    pub fn from_raw(v: i64) -> KGConfidenceBand {
        match v {
            0 => KGConfidenceBand::Unknown,
            1 => KGConfidenceBand::Low,
            2 => KGConfidenceBand::Medium,
            4 => KGConfidenceBand::High,
            6 => KGConfidenceBand::Certain,
            _ => KGConfidenceBand::Unknown,
        }
    }
}
