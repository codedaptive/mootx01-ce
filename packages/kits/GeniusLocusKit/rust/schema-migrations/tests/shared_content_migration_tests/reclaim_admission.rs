use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{SharedContentMigrationExt, SharedContentMigrationRecord, SharedContentMigrationState, SharedContentMigrationStore};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

use crate::estate_format_write_log::CountingStorage;
use super::support::NOW;

#[test]
fn complete_shared_content_reclaim_requires_admission_and_skips_nonpending() {
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let (storage, log) = CountingStorage::wrap(backing);
    let drawer_store = InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(Arc::new(drawer_store), OwnerCredentials::new("reclaim-admission"), 0, 100).unwrap();
    storage.migrate(&SharedContentMigrationStore::schema_declaration()).unwrap();
    SharedContentMigrationStore::new(Arc::clone(&storage)).save(&SharedContentMigrationRecord {
        state: SharedContentMigrationState::Complete,
        detected_layout: "current".into(),
        legacy_chunk_ids: vec![], legacy_vector_keys: vec![], protected_baseline: BTreeMap::new(),
        rebuild_cursor: None, rebuilt_content_count: 0, estimated_reclaimable_bytes: None,
        reclaimed_bytes: None, legacy_chunk_count: None, legacy_vector_key_count: None,
        ensemble_fingerprint: None, provider_generations: None, circuit_breaker: None,
    }, NOW).unwrap();
    log.clear();
    let error = coord.complete_shared_content_reclaim(&handle, None, NOW).unwrap_err();
    assert_eq!(error.to_string(), "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade");
    assert!(log.attempts().is_empty());
    assert!(log.tables_read().is_empty());
    assert!(coord.complete_shared_content_reclaim(&handle, Some(&mint_schema_upgrade_admission()), NOW).unwrap().is_none());
    assert!(log.attempts().is_empty());
}
