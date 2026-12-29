// codechi:test zut
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};

use super::estate_format_reason;

#[test]
fn estate_format_reason_gives_each_refusal_its_text() {
    let current = EstateFormatVersion { major: 1, minor: 19 };
    let older = EstateFormatVersion { major: 1, minor: 4 };
    let rows = [
        ("storage", EstateFormatError::Storage("disk gone".to_string()), "disk gone"),
        (
            "unsupported",
            EstateFormatError::Unsupported { found: EstateFormatVersion { major: 2, minor: 0 }, current },
            "estate format 2.0 is not directly supported by GLK 1.19",
        ),
        (
            "below floor",
            EstateFormatError::BelowCompiledFloor { found: older, floor: EstateFormatVersion { major: 1, minor: 5 } },
            "estate format 1.4 is below this build's compiled migration floor 1.5",
        ),
        (
            "migration required",
            EstateFormatError::MigrationRequired {
                current,
                cause: MigrationRequiredCause::FormatStamp { stored: older, required: current },
            },
            "estate format 1.4 requires migration to 1.19; run mootx01 upgrade with the estate stopped",
        ),
    ];
    let failed: Vec<_> = rows
        .iter()
        .map(|(name, error, expected)| (name, estate_format_reason(error), expected))
        .filter(|(_, actual, expected)| actual != *expected)
        .collect();
    assert!(failed.is_empty(), "failed rows (name, actual, expected): {failed:?}");
}
