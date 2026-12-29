// codechi:test zut
use genius_locus_kit::estate_format::{EstateFormatVersion as Version, MigrationRequiredCause};
use genius_locus_kit_migrations::{admit_stamp, MigrationChainError, StampAdmission};

#[test]
fn admit_stamp_answers_every_rung() {
    let future = Version { major: 9, minor: 9 };
    let rows = [
        ("missing stamp", None, Some(Version::V1_5), false, false,
         Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::Unstamped })),
        ("current before floor and flags", Some(Version::V1_19), Some(future), false, false,
         Ok(StampAdmission::Current)),
        ("future before flags", Some(future), Some(Version::V1_5), false, false,
         Err(MigrationChainError::UnsupportedFuture { found: future, current: Version::V1_19 })),
        ("below floor before offline", Some(Version::V1_0), Some(Version::V1_5), false, false,
         Err(MigrationChainError::BelowCompiledFloor { found: Version::V1_0, floor: Version::V1_5 })),
        ("not admitted before missing chain", Some(Version::V1_5), Some(Version::V1_5), false, false,
         Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::FormatStamp { stored: Version::V1_5, required: Version::CURRENT } })),
        ("not admitted without floor", Some(Version::V1_0), None, false, true,
         Err(MigrationChainError::MigrationRequired { cause: MigrationRequiredCause::FormatStamp { stored: Version::V1_0, required: Version::CURRENT } })),
        ("missing chain", Some(Version::V1_5), Some(Version::V1_5), true, false,
         Err(MigrationChainError::NoHistoricalMigrationsCompiled {
             found: Version::V1_5, current: Version::V1_19,
         })),
        ("missing chain without floor", Some(Version::V1_0), None, true, false,
         Err(MigrationChainError::NoHistoricalMigrationsCompiled {
             found: Version::V1_0, current: Version::V1_19,
         })),
        ("historical at floor", Some(Version::V1_5), Some(Version::V1_5), true, true,
         Ok(StampAdmission::Historical { found: Version::V1_5 })),
        ("historical above floor", Some(Version::V1_18), Some(Version::V1_5), true, true,
         Ok(StampAdmission::Historical { found: Version::V1_18 })),
        ("historical without floor", Some(Version::V1_0), None, true, true,
         Ok(StampAdmission::Historical { found: Version::V1_0 })),
    ];
    for (name, stamp, floor, offline, chain, expected) in rows {
        assert_eq!(admit_stamp(stamp, floor, offline, chain), expected, "{name}");
    }
}

#[test]
fn upgrade_storage_requires_admission_before_any_storage_call() {
    let recorder = std::sync::Arc::new(crate::upgrade_recorder::UpgradeRecorder::default());
    let storage: std::sync::Arc<dyn persistence_kit::Storage> = recorder.clone();
    let error = genius_locus_kit_migrations::upgrade_storage(&storage, None).unwrap_err();
    assert!(matches!(error, MigrationChainError::NotAdmitted(_)));
    assert_eq!(error.to_string(), "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade");
    assert!(recorder.0.lock().unwrap().is_empty());
}

#[test]
fn no_historical_migrations_compiled_text() {
    assert_eq!(
        MigrationChainError::NoHistoricalMigrationsCompiled {
            found: Version::V1_5,
            current: Version::V1_19,
        }.to_string(),
        "this GLK 1.19 build contains no historical migration capsules"
    );
}
