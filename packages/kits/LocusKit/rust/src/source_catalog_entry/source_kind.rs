/// What class of external source a `SourceCatalogEntry` records.
///
/// Stored as its raw `i64` so the column round-trips a stable integer, and
/// decoded with a fail-closed fallback to `User` for unrecognised raws —
/// the same safe-baseline convention every operational enum follows. The
/// cases mirror `LearnedReferenceSource` (`learned_reference.rs`): the
/// acquisition channel a reference is learned through is the same
/// vocabulary as the kind of source it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum SourceKind {
    User = 0,
    Federation = 1,
    HouseholdPairing = 2,
    FleetPairing = 3,
    TierInheritance = 4,
    PairedEstate = 5,
}
