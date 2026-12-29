// Shared setup of the capture-batch wing-lexicon tests: the estates, frames and row readers.

use corpus_kit::EmbeddingModelConfig;
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use crate::test_support::attached_corpus;
use crate::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, StorageRow, TypedValue};
use std::sync::Arc;

pub(super) const NOW: i64 = 1_790_000_100_000;

/// A fresh in-memory estate with a corpus registered, so the
/// wing-lexicon observer is installed on its source transactions.
pub(super) fn open() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let mut coordinator = EstateCoordinator::new();
    let shared = Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)));
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(shared.clone(), NOW, None).unwrap());
    let handle = coordinator.open(estate, OwnerCredentials::new("batch-fold"), 0, 100).unwrap();
    let backing: Arc<dyn Storage> = shared;
    let corpus = attached_corpus(&coordinator, &handle, backing.clone(), vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&WingLexiconStore::payload_schema_declaration()).unwrap();
    coordinator.register_corpus(&handle, corpus).expect("register corpus");
    (coordinator, handle, backing)
}

pub(super) fn frame(text: &str, wing: &str, lineage: Option<uuid::Uuid>) -> CaptureFrame {
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "notes",
        LatticeAnchor::udc("100"), "batch-fold", "deterministic");
    frame.wing = Some(wing.into());
    frame.lineage_id = lineage;
    frame
}

pub(super) fn rows(backing: &Arc<dyn Storage>, table: &str) -> Vec<StorageRow> {
    backing.row_store().query(table, None, &[], None, None).unwrap()
}

pub(super) fn int(row: &StorageRow, column: &str) -> i64 {
    match row.get(column) { Some(TypedValue::Int(n)) | Some(TypedValue::Bitmap(n)) => *n, _ => 0 }
}

pub(super) fn text(row: &StorageRow, column: &str) -> String {
    match row.get(column) { Some(TypedValue::Text(t)) => t.clone(), _ => String::new() }
}

pub(super) fn drawer_state(backing: &Arc<dyn Storage>, id: &str) -> i64 {
    let row = rows(backing, "drawers").into_iter().find(|r| text(r, "id") == id).expect("drawer row");
    int(&row, "adjectiveBitmap") & 0x3f
}

/// A per-test SQLite estate directory, removed when the test ends.
pub(super) struct TempDir(std::path::PathBuf);
impl Drop for TempDir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

/// A fresh SQLite estate with a corpus registered, behind the
/// coordinator's `BEGIN IMMEDIATE` bracket (the batch transaction nests
/// as a savepoint). Hold the `TempDir` for the test's lifetime.
pub(super) fn open_sqlite() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>, TempDir) {
    let dir = TempDir(std::env::temp_dir().join(format!("glk-batch-fold-sqlite-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir_all(&dir.0).unwrap();
    let path = dir.0.join("estate.sqlite3");
    let store = Arc::new(locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(
        path.to_str().unwrap(), NOW, None, 5.0).unwrap());
    let backing = store.storage().expect("sqlite storage");
    let mut coordinator = EstateCoordinator::new();
    let estate: Arc<dyn DrawerStore> = store;
    let handle = coordinator.open(estate, OwnerCredentials::new("batch-fold"), 0, 100).unwrap();
    let corpus = attached_corpus(&coordinator, &handle, backing.clone(), vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&WingLexiconStore::payload_schema_declaration()).unwrap();
    coordinator.register_corpus(&handle, corpus).expect("register corpus");
    (coordinator, handle, backing, dir)
}
