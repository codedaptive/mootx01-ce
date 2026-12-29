use std::fs;
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use crate::geometry_support::{make_raw_reserve_estate, read_reserve_bytes, scratch_path};

const NOW: i64 = 1_755_000_000_000;

#[test]
fn the_chain_never_normalizes_and_the_path_run_with_no_connection_open_does() {
    let (_scratch, path) = scratch_path("online-open");
    let owner = OwnerCredentials::new("online-geometry-test");
    make_raw_reserve_estate(&path, 3, &owner).unwrap();
    let path_str = path.to_str().unwrap();
    let store = SqliteDrawerStore::from_path(path_str, NOW, None, 5.0).unwrap();
    let storage = store.storage().unwrap();
    EstateFormatStore::new(storage.clone()).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(
        Arc::new(store) as Arc<dyn DrawerStore>, owner,
        0, i64::MAX,
    ).unwrap();

    assert_eq!(read_reserve_bytes(&path), Some(12));
    let wal = format!("{path_str}-wal");
    let before = (fs::read(&path).unwrap(), fs::read(&wal).ok());
    coord.run_migration_chain(&handle, NOW, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let after = (fs::read(&path).unwrap(), fs::read(&wal).ok());
    assert_eq!(after, before);

    coord.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(read_reserve_bytes(&path), Some(12));

    coord.close(&handle).unwrap();
    drop(coord);
    drop(storage);
    genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(read_reserve_bytes(&path), Some(0));
}
