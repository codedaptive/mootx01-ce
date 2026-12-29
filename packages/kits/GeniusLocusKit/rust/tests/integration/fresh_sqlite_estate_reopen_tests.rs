use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::{estate_database_classifier, hydration, EstateCoordinator};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;

#[test]
fn fresh_sqlite_glk_estate_provisions_and_reopens() {
    provision_and_reopen("glk", EstateKind::Glk);
}

#[test]
fn fresh_sqlite_locus_only_estate_provisions_and_reopens() {
    provision_and_reopen("locus_only", EstateKind::LocusOnly);
}

fn provision_and_reopen(name: &str, kind: EstateKind) {
    let scratch = ScratchDir::new(name);
    let path = scratch.file("estate.sqlite");
    let token = estate_database_classifier::sqlite_file(scratch.join("estate.sqlite").as_path())
        .unwrap().expect("fresh SQLite path");
    let estate_id = Uuid::new_v4();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
        estate_id, BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 }
    )).unwrap());
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(
        Arc::clone(&storage), 1_750_000_000_000, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.provision(token, store, Arc::clone(&storage), None,
        OwnerCredentials::new("fresh-sqlite-test"), EstateProvisionParams {
            estate_name: "Fresh SQLite".into(), kind, zoom_window_low: 1, zoom_window_high: 10,
            framework_profile: "KnowledgeWork".into(), sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Ephemeral,
        }, vec![EmbeddingModelConfig::Deterministic]).unwrap_or_else(|error| panic!("{name}: provision failed: {error:?}"));
    if kind == EstateKind::Glk {
        assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), hydration::composite_schema().version, "{name}");
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_19), "{name}");
    }
    let drawer = coordinator.capture(&handle, CaptureFrame::new("A drawer survives reopening",
        CaptureChannel::Typed, "reopen", LatticeAnchor::udc("004"), "fresh-sqlite-test", "test-v1"),
        1_750_000_000_000).unwrap();
    coordinator.close(&handle).unwrap();
    drop(coordinator);
    drop(storage);
    let reopened_storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
        estate_id, BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 }
    )).unwrap());
    let reopened_store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(
        Arc::clone(&reopened_storage), 1_750_000_000_000, None).unwrap());
    let mut reopened = EstateCoordinator::new();
    let handle = reopened.open(reopened_store, OwnerCredentials::new("fresh-sqlite-test"), 1, 10)
        .unwrap_or_else(|error| panic!("{name}: reopen failed: {error:?}"));
    if kind == EstateKind::Glk {
        reopened.wire_substores(&handle, EstateKind::Glk, Arc::clone(&reopened_storage),
            vec![EmbeddingModelConfig::Deterministic], 1_750_000_000_000)
            .unwrap_or_else(|error| panic!("{name}: serve wiring failed: {error}"));
    }
    let drawers = reopened.get_drawers(&handle, &[&drawer.id]).unwrap();
    assert_eq!(drawers.len(), 1, "{name}");
    assert_eq!(drawers[0].id, drawer.id, "{name}");
    assert_eq!(drawers[0].content, "A drawer survives reopening", "{name}");
    if kind == EstateKind::Glk {
        assert_eq!(reopened_storage.current_schema_version_for("GeniusLocusKit").unwrap(), hydration::composite_schema().version, "{name}");
        assert_eq!(EstateFormatStore::new(Arc::clone(&reopened_storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_19), "{name}");
    }
    reopened.close(&handle).unwrap();
}
