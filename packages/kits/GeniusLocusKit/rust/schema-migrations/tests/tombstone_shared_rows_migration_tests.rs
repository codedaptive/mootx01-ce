#![cfg(feature = "migration-v1-17-to-v1-18")]
// codechi:test rit
//! The 1.17 → 1.18 tombstone shared-rows hop. A tombstone CorpusKit wrote
//! before it recorded bit 16 gains the bit, so CorpusKit's release sweep, which
//! reads `shared_rows_retained_content_ids`, deletes whatever shared-family
//! rows the removal kept. Twin of Swift's TombstoneSharedRowsMigrationTests.
use std::sync::Arc;

use corpus_kit::index_state_store::{CorpusIndexState, CorpusIndexStateStore};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::{
    migrate_tombstone_shared_rows, MigrationChainExt, TombstoneSharedRowsMigrationError,
};
use locus_kit::drawer_store::DrawerStore;
use persistence_kit::Storage;

const NOW: i64 = 1_790_400_000_000;

/// Seed `storage` at `format` with one live row, one tombstone written without
/// bit 16 (`legacy`) and one written with it (`marked`).
fn seed(storage: &Arc<dyn Storage>, format: EstateFormatVersion) -> CorpusIndexStateStore {
    storage.migrate(&CorpusIndexStateStore::schema_declaration()).unwrap();
    EstateFormatStore::new(Arc::clone(storage)).stamp(format, NOW).unwrap();
    let index_state = CorpusIndexStateStore::new(Arc::clone(storage));
    for id in ["live", "legacy", "marked"] {
        index_state
            .advance(&CorpusIndexState {
                content_id: id.to_string(),
                revision: 3,
                digest: format!("digest-{id}"),
                index_version: 1,
                applied_cursor: Some(format!("cursor-{id}")),
                updated_at_millis: NOW,
                operational_bitmap: 0,
            })
            .unwrap();
    }
    index_state.soft_remove("legacy", NOW, false).unwrap();
    index_state.soft_remove("marked", NOW, true).unwrap();
    index_state
}

fn in_memory_storage() -> Arc<dyn Storage> {
    Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(uuid::Uuid::new_v4()))
}

#[test]
fn a_tombstone_without_bit_16_gains_it_and_other_rows_are_untouched() {
    let storage = in_memory_storage();
    let index_state = seed(&storage, EstateFormatVersion::V1_17);
    let live = index_state.state("live").unwrap();
    let marked = index_state.state("marked").unwrap();
    assert_eq!(index_state.shared_rows_retained_content_ids().unwrap(), vec!["marked".to_string()]);

    let later = NOW + 60_000;
    let report = migrate_tombstone_shared_rows(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), later).unwrap();
    assert_eq!(report.marked, 1);
    let legacy = index_state.state("legacy").unwrap().expect("legacy row");
    assert!(legacy.is_removed() && legacy.is_shared_rows_retained());
    assert_eq!(
        legacy.operational_bitmap, 65_537,
        "bit 0 (removed) and bit 16 (shared rows retained) and nothing else"
    );
    assert_eq!(legacy.applied_cursor.as_deref(), Some("cursor-legacy"), "the applied cursor is kept");
    assert_eq!(index_state.state("live").unwrap(), live, "a live row is not written");
    assert_eq!(index_state.state("marked").unwrap(), marked, "a marked tombstone is not written");
    assert_eq!(
        index_state.shared_rows_retained_content_ids().unwrap(),
        vec!["legacy".to_string(), "marked".to_string()],
        "the release sweep now reads the legacy tombstone"
    );
    assert_eq!(
        EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::V1_18)
    );

    let again = migrate_tombstone_shared_rows(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), later + 1).unwrap();
    assert_eq!(again.marked, 0, "a 1.18 stamp is a no-op");
    assert_eq!(index_state.state("legacy").unwrap(), Some(legacy));
}

#[test]
fn any_other_stamp_is_refused_before_a_write() {
    // The hop accepts 1.17 and, as a no-op, 1.18; 1.16 is below it and 1.20 is
    // above it, so both are refused.
    for stamp in [EstateFormatVersion::V1_16, EstateFormatVersion { major: 1, minor: 20 }] {
        let storage = in_memory_storage();
        let index_state = seed(&storage, stamp);
        let before = index_state.all_states().unwrap();
        assert_eq!(
            migrate_tombstone_shared_rows(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW),
            Err(TombstoneSharedRowsMigrationError::UnsupportedFormat(Some(stamp)))
        );
        assert_eq!(index_state.all_states().unwrap(), before, "{stamp}: no row is written");
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(stamp));
    }
}

/// The offline chain runs the hop for a 1.17 stamp, then the 1.18 -> 1.19 stamp
/// hop: a 1.17 estate opened through a coordinator leaves the chain at 1.19 with
/// the legacy tombstone marked.
#[test]
fn the_migration_chain_runs_the_hop_before_the_stamp_hop() {
    assert_eq!(EstateFormatVersion::CURRENT, EstateFormatVersion::V1_19);
    let store = Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(NOW, None).unwrap());
    let storage: Arc<dyn Storage> = store.storage().expect("InMemoryDrawerStore exposes storage");
    let index_state = seed(&storage, EstateFormatVersion::V1_17);
    let live_before = index_state.state("live").unwrap();
    let mut coord = genius_locus_kit::EstateCoordinator::new();
    let handle = coord
        .open(store as Arc<dyn DrawerStore>,
            locus_kit::estate_types::OwnerCredentials::new("tombstone-shared-rows-chain"), 0, 100)
        .unwrap();
    coord.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    let legacy = index_state.state("legacy").unwrap().expect("legacy row");
    assert!(legacy.is_shared_rows_retained());
    assert_eq!(legacy.operational_bitmap, 65_537, "the chain's hop sets bit 16 on the legacy tombstone");
    assert_eq!(index_state.state("live").unwrap(), live_before, "the chain leaves the live row unchanged");
    assert_eq!(
        EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(),
        Some(EstateFormatVersion::V1_19),
        "the chain ends at 1.19: the tombstone hop stamps 1.18 and the stamp hop 1.19"
    );
}
