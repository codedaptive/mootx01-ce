use std::sync::Arc;

use convergence_kit::engine::SyncEngine;
use convergence_kit::federation::{fed_sync_schema_declaration, FederationRelay, FederationSyncEngine, LocalIdentity};
use convergence_kit::types::{SyncError, SyncManifest, SyncState};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{SchemaDeclaration, StorageError};

#[test]
fn below_floor_convergence_upgrades_then_enables_sync() {
    let scratch = crate::scratch::ScratchDir::new("convergence-upgrade");
    let store = SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), 1_700_000_000_000, None, 5.0).unwrap();
    let storage = store.storage().unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_18, 1_700_000_000_000).unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(
        Arc::new(store) as Arc<dyn DrawerStore>, OwnerCredentials::new("convergence-upgrade"), 0, i64::MAX,
    ).unwrap();
    let current = fed_sync_schema_declaration();
    let before_fence = SchemaDeclaration::new(
        "ConvergenceKitFederation", 7,
        current.tables.into_iter().filter(|table| table.name != "_fed_outbound_fence").collect(),
    );
    storage.migrate(&before_fence).unwrap();
    let manifest = SyncManifest::new("GeniusLocusKit", 1, "upgrade-test", vec![]);
    let mut engine = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()),
    );
    assert_eq!(engine.enable(manifest.clone(), Arc::clone(&storage)), Err(SyncError::SchemaUpgradeRequired {
        detail: "ensure _fed_sync_meta: frozen schema requires migration: ConvergenceKitFederation; run mootx01 upgrade".into(),
    }));
    assert_eq!(storage.open(&fed_sync_schema_declaration()), Err(StorageError::FrozenSchemaRequiresMigration {
        kit_id: "ConvergenceKitFederation".into(), stored_version: 7, declared_version: 8,
    }));
    assert_eq!(storage.current_schema_version_for("ConvergenceKitFederation").unwrap(), 7);
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let admitted = genius_locus_kit_migrations::upgrade_storage(&storage, Some(&token)).unwrap();
    coord.continue_upgrade(&handle, admitted, Some(&token), &crate::upgrade_queue::upgrade_queue(), 1_700_000_000_000,
                           vec![EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(storage.current_schema_version_for("ConvergenceKitFederation").unwrap(), 8);
    engine.enable(manifest, Arc::clone(&storage)).unwrap();
    assert!(matches!(engine.state(), SyncState::Enabled { zone, .. } if zone == "upgrade-test"));
    engine.disable().unwrap();
    coord.close(&handle).unwrap();
}
