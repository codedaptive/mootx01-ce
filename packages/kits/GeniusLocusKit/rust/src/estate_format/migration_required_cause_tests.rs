use super::MigrationRequiredCause;
use crate::estate_format::EstateFormatVersion;

#[test]
fn migration_required_cause_display() {
    for (cause, expected) in [
        (
            MigrationRequiredCause::Unstamped,
            "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped",
        ),
        (
            MigrationRequiredCause::StorageLayout { stored: 0, required: 1 },
            "estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped",
        ),
        (
            MigrationRequiredCause::FormatStamp { stored: EstateFormatVersion::V1_18, required: EstateFormatVersion::CURRENT },
            "estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped",
        ),
        (
            MigrationRequiredCause::KitSchema { kit: "LocusKit".into(), stored: 21, required: 22 },
            "LocusKit schema 21 requires migration to 22; run mootx01 upgrade with the estate stopped",
        ),
    ] {
        assert_eq!(cause.to_string(), expected, "{cause:?}");
    }
}
