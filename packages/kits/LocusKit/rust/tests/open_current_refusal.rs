use std::sync::Arc;
use locus_kit::container_fingerprint_store::ContainerFingerprintStore;
use locus_kit::error::LocusKitError;
use locus_kit::node_bundle_store::NodeBundleStore;
use locus_kit::{drawer_fingerprint_refresh, fact_source_regrade, kg_fact_search_projection_backfill, schema};
use crate::open_current_support::ScriptedStorage;

#[test]
fn open_current_rows() {
    for (version, empty, frozen, created, calls) in [
        (0, true, false, Some(true), vec!["version:LocusKit", "has_no_tables", "open:LocusKit:25:0"]),
        (0, false, false, None, vec!["version:LocusKit", "has_no_tables"]),
        (10, false, false, None, vec!["version:LocusKit"]),
        (19, false, false, None, vec!["version:LocusKit"]),
        (24, false, false, None, vec!["version:LocusKit"]),
        (25, false, false, Some(false), vec!["version:LocusKit", "open:LocusKit:25:0"]),
        (25, false, true, Some(false), vec!["version:LocusKit", "open_existing:LocusKit:25:0"]),
        (19, false, true, None, vec!["version:LocusKit"]),
        (0, true, true, None, vec!["version:LocusKit"]),
    ] {
        let storage = ScriptedStorage::new(version, empty);
        let result = schema::open_current(&storage, frozen);
        if let Some(expected) = created {
            assert_eq!(result, Ok(expected), "version={version}, frozen={frozen}");
        } else {
            assert!(matches!(result, Err(LocusKitError::MigrationRequired { stored, required: 25 }) if stored == i64::from(version)), "version={version}, frozen={frozen}");
        }
        assert_eq!(storage.calls(), calls, "version={version}, frozen={frozen}");
    }
    assert_eq!(schema::schema().version, 25);
    assert!(schema::schema().migrations.is_empty());
    assert_eq!(LocusKitError::MigrationRequired { stored: 19, required: 25 }.to_string(),
        "LocusKit schema 19 is older than the current 25; run mootx01 upgrade");
}

#[cfg(feature = "test-seams")]
#[test]
fn drawer_store_refuses_old_schema() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::inbound_sync::InboundSyncStorage;
    use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
    use persistence_kit::Storage;
    for wrapper in ["direct", "sensitivity", "inbound"] {
        let base = Arc::new(ScriptedStorage::new(19, false));
        let storage: Arc<dyn Storage> = match wrapper {
            "sensitivity" => Arc::new(SensitivityFilteredStorage::new(base.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock())),
            "inbound" => Arc::new(InboundSyncStorage::new(base.clone(), crate::support::fixed_clock::fixed_clock())),
            _ => base.clone(),
        };
        let error = InMemoryDrawerStore::with_dyn_storage(storage, 0, None).err().unwrap();
        assert!(matches!(error, LocusKitError::MigrationRequired { stored: 19, required: 25 }), "wrapper={wrapper}");
        assert_eq!(base.calls(), ["version:LocusKit"], "wrapper={wrapper}");
    }
}

#[test]
fn container_fingerprint_store_refuses_old_schema() {
    let storage = Arc::new(ScriptedStorage::new(19, false));
    let error = ContainerFingerprintStore::new(storage.clone()).err().unwrap();
    assert!(matches!(error, LocusKitError::MigrationRequired { stored: 19, required: 25 }));
    assert_eq!(storage.calls(), ["version:LocusKit"]);
}

#[test]
fn node_bundle_store_refuses_old_schema() {
    let storage = Arc::new(ScriptedStorage::new(19, false));
    let error = NodeBundleStore::new(storage.clone()).err().unwrap();
    assert!(matches!(error, LocusKitError::MigrationRequired { stored: 19, required: 25 }));
    assert_eq!(storage.calls(), ["version:LocusKit"]);
}

#[test]
fn backfill_accepted_refuses_old_schema() {
    let storage = ScriptedStorage::new(19, false);
    assert!(matches!(fact_source_regrade::backfill_accepted(&storage, 0), Err(LocusKitError::MigrationRequired { stored: 19, required: 25 })));
    assert_eq!(storage.calls(), ["version:LocusKit"]);
}

#[test]
fn backfill_lax_refuses_old_schema() {
    let storage = ScriptedStorage::new(19, false);
    assert!(matches!(fact_source_regrade::backfill_lax(&storage, 0), Err(LocusKitError::MigrationRequired { stored: 19, required: 25 })));
    assert_eq!(storage.calls(), ["version:LocusKit"]);
}

#[test]
fn drawer_fingerprint_backfill_refuses_old_schema() {
    let storage = ScriptedStorage::new(19, false);
    assert!(matches!(drawer_fingerprint_refresh::backfill(&storage), Err(LocusKitError::MigrationRequired { stored: 19, required: 25 })));
    assert_eq!(storage.calls(), ["version:LocusKit"]);
}

#[test]
fn search_projection_backfill_refuses_old_schema() {
    let storage = ScriptedStorage::new(19, false);
    assert!(matches!(kg_fact_search_projection_backfill::run(&storage, &|_, _, _| String::new(), "v1"), Err(LocusKitError::MigrationRequired { stored: 19, required: 25 })));
    assert_eq!(storage.calls(), ["version:LocusKit"]);
}
