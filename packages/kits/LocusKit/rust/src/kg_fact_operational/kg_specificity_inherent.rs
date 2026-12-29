use super::*;

impl KGSpecificity {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    pub fn from_raw(v: i64) -> KGSpecificity {
        match v {
            0 => KGSpecificity::General,
            2 => KGSpecificity::Domain,
            4 => KGSpecificity::Specific,
            6 => KGSpecificity::Instance,
            _ => KGSpecificity::General,
        }
    }
}
