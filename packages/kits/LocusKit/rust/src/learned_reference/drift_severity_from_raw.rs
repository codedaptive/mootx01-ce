use super::DriftSeverity;

impl DriftSeverity {
    pub fn from_raw(raw: i64) -> DriftSeverity {
        match raw {
            0 => DriftSeverity::None,
            16 => DriftSeverity::Minor,
            32 => DriftSeverity::Major,
            48 => DriftSeverity::Critical,
            _ => DriftSeverity::None,
        }
    }
}
