// codechi:test rit
//! The capsule on a SQLite estate rewrites the sidecar, and a fresh store loads it as current.

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

use std::sync::Arc;

use engram_lib::Engram;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::WholeRecordFloatVacuumMigrationExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::Storage;
use synapsekit::VectorStore;

use super::support::{kind_count, ordered_ids, read_stamp, seed_rows, MODEL, NOW};

// ---------------------------------------------------------------------------
// §4 SQLite: the sidecar is rewritten and a fresh store loads it as current
// ---------------------------------------------------------------------------

#[test]
fn sqlite_estate_sidecar_is_rebuilt_and_loads_without_a_rebuild() {
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    // The estate's directory goes when the test ends, pass or panic.
    let dir = scratch::ScratchDir::new("mig17");
    let path = dir.join("estate.sqlite");
    let path_str = path.display().to_string();
    let store = Arc::new(SqliteDrawerStore::from_path(&path_str, NOW, None, 5.0).expect("sqlite store"));
    let storage: Arc<dyn Storage> = store.storage().expect("storage");
    seed_rows(&storage);
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(EstateFormatVersion::V1_6, NOW)
        .unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig17-sqlite-owner"),
            0,
            100,
        )
        .unwrap();
    let before = ordered_ids(&storage);

    let sidecar = VectorStore::default_sidecar_path(&storage).expect("sqlite has a sidecar path");
    let report = coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!((report.float_rows, report.graph_rows, report.claims_released), (2, 1, 1));
    assert!(sidecar.exists(), "the capsule rewrites the binary sidecar");

    // A fresh store over the vacuumed table finds the sidecar current: no
    // stale-sidecar rebuild, and the binary lane serves the same order.
    let fresh = VectorStore::new(Arc::clone(&storage), Some(sidecar));
    let after: Vec<String> = fresh
        .find_nearest(&Engram::new(0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F), MODEL, 10)
        .unwrap()
        .into_iter()
        .map(|m| m.item_id)
        .collect();
    assert_eq!(after, before);
    assert_eq!(fresh.sidecar_rebuild_count(), 0, "the sidecar the capsule wrote is current");
    assert_eq!(kind_count(&storage, 1), 0);
    // The 1.6→1.7 capsule stamps V1_7 (not the chain's CURRENT).
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_7);
}
