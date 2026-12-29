//! Shared setup for the import tail cost suites: the read-counting SQLite
//! estate, the batch capture, the wing id lookup and the note texts.

use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::test_support::{CountingStorage, DrawerReads};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, TypedValue};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_790_000_100_000;

/// `_scratch` is declared last so it drops after the coordinator and the
/// storage: the estate's directory, with its `-wal` / `-shm` and drain lease,
/// goes when the test ends, pass or fail.
pub(super) struct Env { pub(super) coordinator: EstateCoordinator, pub(super) handle: EstateHandle, pub(super) backing: Arc<dyn Storage>, pub(super) reads: Arc<DrawerReads>, _scratch: crate::scratch::ScratchDir }

pub(super) fn env() -> Env {
    let mut coordinator = EstateCoordinator::new();
    let reads = Arc::new(DrawerReads::default());
    // SQLite, as an estate runs, provides the indexed reads measured here.
    // A directory of its own: an estate's drain lease sits beside its
    // database, and one in the temp root would be shared by every process.
    let scratch = crate::scratch::ScratchDir::new("import-tail-cost");
    let path = scratch.join("estate.sqlite");
    let inner: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 })).unwrap());
    let backing: Arc<dyn Storage> = Arc::new(CountingStorage { inner, reads: reads.clone() });
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(backing.clone(), NOW, None).unwrap());
    let handle = coordinator.open(estate, OwnerCredentials::new("import-tail-cost"), 0, 100).unwrap();
    let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    register_attached(&mut coordinator, &handle, corpus);
    Env { coordinator, handle, backing, reads, _scratch: scratch }
}

fn frame(text: &str, wing: &str, room: &str) -> CaptureFrame {
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, room, LatticeAnchor::udc("100"), "import-tail-cost", "deterministic");
    frame.wing = Some(wing.into());
    frame
}

/// Capture `texts` into `wing`/`room` as one batch. The attached corpus
/// reads the captured drawers directly; no index or embedding is built.
pub(super) fn file(env: &mut Env, wing: &str, room: &str, texts: &[String]) -> Vec<String> {
    let frames = texts.iter().map(|t| frame(t, wing, room)).collect();
    // The registered source-mutation observer still folds the wing lexicon;
    // cohort reads and fold counts do not consume SSC enrichment.
    let drawers = env.coordinator.estate_for(&env.handle).unwrap().capture_batch(frames, NOW).unwrap();
    drawers.into_iter().map(|d| d.id).collect()
}

pub(super) fn wing_id(env: &Env, name: &str) -> String {
    env.backing.row_store().query("nodes", None, &[], None, None).unwrap().into_iter()
        .find(|row| row.get("depth") == Some(&TypedValue::Int(1)) && row.get("display_name") == Some(&TypedValue::Text(name.into())))
        .and_then(|row| match row.get("id") { Some(TypedValue::Text(id)) => Some(id.to_lowercase()), Some(TypedValue::Uuid(id)) => Some(id.to_string()), _ => None })
        .expect("wing node")
}

pub(super) fn texts(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{prefix} note {i} about the harbour ferry timetable and tide {}", i % 5)).collect()
}
