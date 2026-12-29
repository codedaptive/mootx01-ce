use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit_migrations::MigrationChainError;

use super::estate_format_refusal;

#[test]
fn estate_format_refusal_maps_each_format_error_to_its_chain_error() {
    let current = EstateFormatVersion { major: 1, minor: 19 };
    let older = EstateFormatVersion { major: 1, minor: 18 };
    let newer = EstateFormatVersion { major: 1, minor: 20 };
    let cases = [
        (
            "unstamped",
            EstateFormatError::MigrationRequired { current, cause: MigrationRequiredCause::Unstamped },
            MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped },
            "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped",
        ),
        (
            "older stamp",
            EstateFormatError::MigrationRequired {
                current,
                cause: MigrationRequiredCause::FormatStamp { stored: older, required: current },
            },
            MigrationChainError::MigrationRequired {
                cause: MigrationRequiredCause::FormatStamp { stored: older, required: current },
            },
            "estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped",
        ),
        (
            "newer stamp",
            EstateFormatError::Unsupported { found: newer, current },
            MigrationChainError::UnsupportedFuture { found: newer, current },
            "estate format 1.20 is newer than this GLK 1.19 runtime",
        ),
        (
            "below floor",
            EstateFormatError::BelowCompiledFloor { found: older, floor: current },
            MigrationChainError::BelowCompiledFloor { found: older, floor: current },
            "estate format 1.18 is below this build's compiled migration floor 1.19",
        ),
        (
            "storage error",
            EstateFormatError::Storage("disk gone".to_string()),
            MigrationChainError::Storage("estate format storage failure: disk gone".to_string()),
            "estate-format store: estate format storage failure: disk gone",
        ),
    ];
    for (name, error, expected, expected_text) in cases {
        let refusal = estate_format_refusal(&error);
        assert_eq!(refusal, expected, "{name}");
        assert_eq!(refusal.to_string(), expected_text, "{name}");
    }
}
