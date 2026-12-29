use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::content::CorpusContentSource;
use corpus_kit::document_store::CorpusDocumentStore;
use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use locus_kit::dataset_handle::DATASET_HANDLE_EMBEDDING_MODEL_ID;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, Storage, TypedValue};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::intake::LocusDrawerContentSource;
use genius_locus_kit::test_support::{attached_corpus, cohort_records};
use genius_locus_kit::test_support::{CountingStorage, DrawerReads};

const NOW: i64 = 1_790_000_100_000;

fn estate() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("cohort-records"), 0, 100).unwrap();
    (coordinator, handle, storage)
}

fn frame(text: &str, model: &str) -> CaptureFrame {
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "notes", LatticeAnchor::udc("100"), "cohort-records", model);
    frame.wing = Some("cohort".into());
    frame
}

fn attached(coordinator: &EstateCoordinator, handle: &EstateHandle, storage: Arc<dyn Storage>) -> Arc<CorpusContentEngine> {
    attached_corpus(coordinator, handle, storage, vec![EmbeddingModelConfig::Deterministic])
}

fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle, frames: Vec<CaptureFrame>) -> Vec<Drawer> {
    let estate = coordinator.estate_for(handle).unwrap();
    estate.capture_batch(frames, NOW).unwrap();
    estate.drawers_in_wing("cohort").unwrap()
}

#[test]
fn attached_records_match_drawer_source() {
    let (coordinator, handle, storage) = estate();
    let corpus = attached(&coordinator, &handle, storage);
    let rows = capture(&coordinator, &handle, vec![
        frame("first literal captured text", "deterministic"),
        frame("second literal captured text", "deterministic"),
        frame("third literal captured text", "deterministic"),
    ]);
    assert_eq!(rows.len(), 3);
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let source = LocusDrawerContentSource::new(coordinator.estate_for(&handle).unwrap().clone());
    let records = cohort_records(&rows, &corpus).unwrap();
    assert_eq!(records, source.records_for(&ids).unwrap());
    let first = rows.iter().find(|row| row.content == "first literal captured text").unwrap();
    assert_eq!(records[&first.id].text, "first literal captured text");
    assert_eq!(records[&first.id].revision, 1);
}

#[test]
fn attached_records_omit_empty_drawer_content() {
    let (coordinator, handle, storage) = estate();
    let corpus = attached(&coordinator, &handle, storage.clone());
    let captured = capture(&coordinator, &handle, vec![
        frame("Harbour ferry at dawn", "deterministic"),
        frame("Tide rises at noon", "deterministic"),
        frame("Lighthouse shines at night", "deterministic"),
    ]);
    let empty = captured.iter().find(|row| row.content == "Harbour ferry at dawn").unwrap();
    let empty_id = empty.id.clone();
    storage.row_store().update(
        "drawers",
        BTreeMap::from([("content".into(), TypedValue::Text(String::new()))]),
        &locus_kit::id_binding::id_eq(Column::new("drawers", "id"), &uuid::Uuid::parse_str(&empty_id).unwrap()),
    ).unwrap();
    let estate = coordinator.estate_for(&handle).unwrap();
    let rows = estate.drawers_in_wing("cohort").unwrap();
    assert_eq!(rows.len(), 3);
    let ids: Vec<&str> = captured.iter().map(|row| row.id.as_str()).collect();
    let records = cohort_records(&rows, &corpus).unwrap();
    let source = LocusDrawerContentSource::new(estate.clone());
    let source_records = source.records_for(&ids).unwrap();
    assert_eq!(records, source_records);
    assert_eq!(records.len(), 2);
    assert!(!records.contains_key(&empty_id));
    assert!(!source_records.contains_key(&empty_id));
    let ordinary = captured.iter().find(|row| row.content == "Tide rises at noon").unwrap();
    assert_eq!(records[&ordinary.id].text, "Tide rises at noon");
}

#[test]
fn standalone_records_use_canonical_document_store() {
    let (coordinator, handle, storage) = estate();
    let corpus = CorpusContentEngine::standalone_on(storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let rows = capture(&coordinator, &handle, vec![frame("drawer text", "deterministic")]);
    assert_eq!(rows.len(), 1);
    CorpusDocumentStore::new(storage).put_with_dense_text("different canonical store text", None, &rows[0].id, NOW).unwrap();
    let records = cohort_records(&rows, &corpus).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[&rows[0].id].text, "different canonical store text");
}

#[test]
fn attached_omits_dataset_handle_drawers() {
    let (coordinator, handle, storage) = estate();
    let corpus = attached(&coordinator, &handle, storage);
    let rows = capture(&coordinator, &handle, vec![
        frame("ordinary captured text", "deterministic"),
        frame("dataset handle text", DATASET_HANDLE_EMBEDDING_MODEL_ID),
    ]);
    assert_eq!(rows.len(), 2);
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let dataset = rows.iter().find(|row| row.content == "dataset handle text").unwrap();
    let source = LocusDrawerContentSource::new(coordinator.estate_for(&handle).unwrap().clone());
    let expected = source.records_for(&ids).unwrap();
    let records = cohort_records(&rows, &corpus).unwrap();
    assert_eq!(expected.len(), 1);
    assert!(!expected.contains_key(&dataset.id));
    assert_eq!(records, expected);
    assert!(!records.contains_key(&dataset.id));
}

#[test]
fn attached_records_read_no_drawer_rows() {
    let reads = Arc::new(DrawerReads::default());
    let inner = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let storage: Arc<dyn Storage> = Arc::new(CountingStorage { inner, reads: reads.clone() });
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage.clone(), NOW, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("cohort-records"), 0, 100).unwrap();
    let corpus = attached(&coordinator, &handle, storage);
    let rows = capture(&coordinator, &handle, vec![
        frame("Harbour ferry at dawn", "deterministic"),
        frame("Tide rises at noon", "deterministic"),
        frame("Lighthouse shines at night", "deterministic"),
    ]);
    assert_eq!(rows.len(), 3);
    let mut records = None;
    let (calls, read_rows) = reads.measure(|| {
        records = Some(cohort_records(&rows, &corpus).unwrap());
    });
    assert_eq!(records.unwrap().len(), 3);
    assert_eq!(calls, 0);
    assert_eq!(read_rows, 0);

    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let source = LocusDrawerContentSource::new(coordinator.estate_for(&handle).unwrap().clone());
    let (source_calls, source_rows) = reads.measure(|| {
        assert_eq!(source.records_for(&ids).unwrap().len(), 3);
    });
    assert!(source_calls > 0);
    assert!(source_rows > 0);
}
