use super::LearnedReferenceSource;

impl LearnedReferenceSource {
    pub fn from_raw(raw: i64) -> LearnedReferenceSource {
        match raw {
            0 => LearnedReferenceSource::User,
            1 => LearnedReferenceSource::Federation,
            2 => LearnedReferenceSource::HouseholdPairing,
            3 => LearnedReferenceSource::FleetPairing,
            4 => LearnedReferenceSource::TierInheritance,
            5 => LearnedReferenceSource::PairedEstate,
            _ => LearnedReferenceSource::User,
        }
    }
}
