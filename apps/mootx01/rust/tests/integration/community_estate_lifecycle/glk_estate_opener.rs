use std::sync::{Arc, Mutex};

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::{drawer_store::DrawerStore, drawer_store_sqlite::SqliteDrawerStore, estate_types::OwnerCredentials};
use mootx01_cli::community::{
    estate_lifecycle::{CommunityEstateOpener, EstateOpenFailure}, GlkEstateOpener, ServedEstate,
};
use uuid::Uuid;

#[test]
fn open_estate_reports_the_real_estate_format() {
    const NOW: i64 = 1_700_000_000_000;
    let future = EstateFormatVersion {
        major: EstateFormatVersion::CURRENT.major,
        minor: EstateFormatVersion::CURRENT.minor + 1,
    };
    let cases = [
        ("current", Some(EstateFormatVersion::CURRENT), None),
        ("historical", Some(EstateFormatVersion::V1_18), Some(EstateOpenFailure::UpgradeRequired { found: Some(EstateFormatVersion::V1_18) })),
        ("future", Some(future), Some(EstateOpenFailure::FormatUnsupported)),
        ("below floor", Some(EstateFormatVersion { major: 0, minor: 9 }), Some(EstateOpenFailure::FormatUnsupported)),
        ("missing", None, Some(EstateOpenFailure::UpgradeRequired { found: None })),
    ];

    for (name, stamp, failure) in cases {
        let dir = tempfile::tempdir().unwrap();
        let database_path = dir.path().join("estate.sqlite");
        let new = genius_locus_kit::estate_database_classifier::sqlite_file(&database_path).unwrap().unwrap();
        let store = Arc::new(SqliteDrawerStore::from_path(database_path.to_str().unwrap(), NOW, None, 5.0).unwrap());
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator.open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("test"), 0, 100).unwrap();
        if let Some(version) = stamp {
            coordinator.create_current_layout(&handle, new, NOW).unwrap();
            EstateFormatStore::new(coordinator.migration_storage(&handle).unwrap()).stamp(version, NOW).unwrap();
        }
        let expected = match failure {
            Some(error) => Err(error),
            None => Ok(Uuid::from_bytes(handle.estate_uuid)),
        };
        let opener = GlkEstateOpener::new(ServedEstate {
            coordinator: Arc::new(Mutex::new(coordinator)),
            handle,
            database_path,
        }, Arc::new(|| NOW));
        assert_eq!(opener.open_estate(), expected, "case: {name}");
    }
}
