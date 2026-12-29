use super::DiarySeverity;

impl DiarySeverity {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    pub fn from_raw(v: i64) -> DiarySeverity {
        match v {
            0 => DiarySeverity::Trace,
            2 => DiarySeverity::Info,
            4 => DiarySeverity::Warning,
            6 => DiarySeverity::Error,
            _ => DiarySeverity::Trace,
        }
    }
}
