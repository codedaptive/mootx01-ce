// codechi:test zut
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};

#[test]
fn migration_required_displays_the_cause() {
    let error = EstateFormatError::MigrationRequired {
        current: EstateFormatVersion::V1_19,
        cause: MigrationRequiredCause::Unstamped,
    };
    assert_eq!(error.to_string(), "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped");
}

#[test]
fn unsupported_displays_both_versions() {
    let error = EstateFormatError::Unsupported {
        found: EstateFormatVersion { major: 2, minor: 0 },
        current: EstateFormatVersion::V1_19,
    };
    assert_eq!(error.to_string(), "estate format 2.0 is not directly supported by GLK 1.19");
}

#[test]
fn storage_displays_the_underlying_reason() {
    let error = EstateFormatError::Storage("missing singleton".into());
    assert_eq!(error.to_string(), "estate format storage failure: missing singleton");
}
