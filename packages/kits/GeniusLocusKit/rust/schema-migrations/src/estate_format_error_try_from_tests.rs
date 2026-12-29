// codechi:test zut
use crate::MigrationChainError;
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion as Version, MigrationRequiredCause};

#[test]
fn try_from_maps_each_catalog_arm() {
    let below = Version { major: 0, minor: 9 };
    let future = Version { major: 9, minor: 9 };
    let current = Version::CURRENT;
    let mut failures = Vec::new();
    for (row, error, expected) in [
        ("below compiled floor",
         MigrationChainError::BelowCompiledFloor { found: below, floor: Version::V1_0 },
         Ok((EstateFormatError::BelowCompiledFloor { found: below, floor: Version::V1_0 },
             "estate format 0.9 is below this build's compiled migration floor 1.0"))),
        ("unsupported future",
         MigrationChainError::UnsupportedFuture { found: future, current },
         Ok((EstateFormatError::Unsupported { found: future, current },
             "estate format 9.9 is not directly supported by GLK 1.19"))),
        ("migration required",
         MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped },
         Ok((EstateFormatError::MigrationRequired { current: Version::CURRENT, cause: MigrationRequiredCause::Unstamped },
             "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"))),
        ("no historical migrations compiled",
         MigrationChainError::NoHistoricalMigrationsCompiled { found: Version::V1_0, current },
         Err(MigrationChainError::NoHistoricalMigrationsCompiled { found: Version::V1_0, current })),
    ] {
        let result = std::panic::catch_unwind(|| {
            let answer = EstateFormatError::try_from(error).map(|mapped| {
                let text = mapped.to_string();
                (mapped, text)
            });
            assert_eq!(answer, expected.map(|(mapped, text)| (mapped, text.to_string())), "{row}");
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
