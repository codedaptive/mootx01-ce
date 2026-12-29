use super::SourceKind;

impl SourceKind {
    /// The stable raw value persisted in the `kind` column.
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode a stored raw with a fail-closed fallback to `User` for
    /// unrecognised values, matching the operational-enum convention.
    pub fn from_raw(raw: i64) -> SourceKind {
        match raw {
            0 => SourceKind::User,
            1 => SourceKind::Federation,
            2 => SourceKind::HouseholdPairing,
            3 => SourceKind::FleetPairing,
            4 => SourceKind::TierInheritance,
            5 => SourceKind::PairedEstate,
            _ => SourceKind::User,
        }
    }
}
