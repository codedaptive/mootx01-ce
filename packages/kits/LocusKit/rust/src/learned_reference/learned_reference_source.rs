/// Acquisition source — cookbook §2.4 bits 13–18 (contiguous). Unrecognised raws
/// fall back to `User`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnedReferenceSource {
    User,
    Federation,
    HouseholdPairing,
    FleetPairing,
    TierInheritance,
    PairedEstate,
}
