use super::SourceType;

impl SourceType {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `SourceType::User` for unrecognised
    /// raw values — `user` is the v0.6 default fallback per cookbook §2.5.
    pub fn from_raw(v: i64) -> SourceType {
        match v {
            0 => SourceType::User,
            1 => SourceType::Observed,
            2 => SourceType::Imported,
            3 => SourceType::Canonical,
            4 => SourceType::Derived,
            5 => SourceType::FederationAggregate,
            6 => SourceType::TierAggregate,
            7 => SourceType::PairedEstate,
            8 => SourceType::Ambient,
            9 => SourceType::Actuator,
            // Raw values 10–63 are reserved for future additions.
            _ => SourceType::User,
        }
    }
}
