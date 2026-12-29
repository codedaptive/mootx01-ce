use super::EnrichmentStatus;

impl EnrichmentStatus {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `EnrichmentStatus::None` for
    /// unrecognised raw values.
    pub fn from_raw(v: i64) -> EnrichmentStatus {
        match v {
            0 => EnrichmentStatus::None,
            1 => EnrichmentStatus::QidPending,
            2 => EnrichmentStatus::QidCompleted,
            3 => EnrichmentStatus::ClosureCached,
            4 => EnrichmentStatus::QidProposed,
            _ => EnrichmentStatus::None,
        }
    }
}
