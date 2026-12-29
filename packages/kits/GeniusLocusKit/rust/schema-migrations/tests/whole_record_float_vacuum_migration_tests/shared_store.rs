// codechi:test rit
//! The capsule runs on the storage's one shared VectorStore.

use std::sync::Arc;

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit_migrations::{WholeRecordFloatVacuumMigrationError, WholeRecordFloatVacuumMigrationExt};
use synapsekit::VectorStore;

use super::support::{graph_count, kind_count, make_estate, NOW};

// ---------------------------------------------------------------------------
// §9 The capsule runs on the storage's one shared VectorStore
// ---------------------------------------------------------------------------

/// The capsule takes its store with `VectorStore::shared_for` on the storage
/// the coordinator holds for the estate (SYNAPSEKIT_SPEC § 11). A live store
/// on that storage opened with a different sidecar makes the lookup refuse, so
/// the capsule fails `VacuumFailed` and no row goes; a store constructed
/// directly would not see the held one and the vacuum would run. With the
/// matching sidecar (none, in memory) the held store is the one the capsule
/// used: the lookup afterwards returns the same `Arc`. Twin of Swift
/// `capsuleUsesTheStoragesSharedVectorStore`.
#[test]
fn capsule_uses_the_storages_shared_vector_store() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_6);

    let other_sidecar =
        std::env::temp_dir().join(format!("glk-mig17-other-{}.vec", uuid::Uuid::new_v4()));
    {
        let _mismatched = VectorStore::shared_for(Arc::clone(&storage), Some(other_sidecar))
            .expect("hold a store with another sidecar");
        match coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW) {
            Err(WholeRecordFloatVacuumMigrationError::VacuumFailed { reason }) => {
                assert!(reason.contains("storeConfigurationMismatch"), "reason: {reason}");
            }
            other => panic!(
                "the capsule must refuse a storage whose live store has another sidecar, got {other:?}"
            ),
        }
        assert_eq!(kind_count(&storage, 1), 2, "the refused lookup deleted nothing");
        assert_eq!(graph_count(&storage), 1);
    }

    let held = VectorStore::shared_for(Arc::clone(&storage), None).expect("hold the store");
    let report = coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).expect("vacuum");
    assert_eq!((report.float_rows, report.graph_rows), (2, 1));
    let after =
        VectorStore::shared_for(Arc::clone(&storage), None).expect("lookup after the capsule");
    assert!(Arc::ptr_eq(&held, &after), "one storage, one store: the lookup returns the held instance");
    assert_eq!(kind_count(&storage, 1), 0);
}
