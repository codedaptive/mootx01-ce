// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::signal_read::SignalReadResult;
use locus_kit::filter::Filter;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::VectorStore;
use uuid::Uuid;

use super::support::{add_encoded_drawers, environment, source_storage, FixedEncoder, MODEL_ID, NOW};

#[test]
fn container_centroid_filing_preserves_caller_instant() {
    let scratch = crate::scratch::ScratchDir::new("centroid-filing");
    let path = scratch.path().join("vectors.sqlite3");
    let storage: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(
        EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
        })).expect("open SQLite vector storage"));
    let (mut coordinator, handle) = source_storage();
    let vectors = Arc::new(VectorStore::open(storage).expect("open vector store"));
    coordinator.register_vector_store(&handle, Arc::clone(&vectors));
    coordinator.register_span_encoder(&handle, Arc::new(FixedEncoder::new()));
    // Three distinct sources are the minimum cohort that publishes a container centroid.
    let ids = add_encoded_drawers(&coordinator, &handle, &vectors, "filing", 3, "filing", "1.0");
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &ids, 1_700_000_000_123)
        .expect("file container vectors through the GLK fold");

    // A separate SQLite read pins the stored TEXT, not a decoded timestamp round trip.
    let connection = persistence_kit::encryption::sqlite_open_v2(&path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).expect("SQLite initialization").expect("open inspection connection");
    let mut statement = connection.prepare("SELECT filed_at FROM vectors WHERE kind = 3")
        .expect("select stored container filing text");
    let filings: Vec<String> = statement.query_map([], |row| row.get(0))
        .expect("query stored filing text").collect::<Result<_, _>>().expect("read TEXT values");
    assert!(!filings.is_empty(), "the real GLK fold must publish container vectors");
    for filing in filings {
        assert_eq!(filing, "2023-11-14T22:13:20.123Z");
    }
}

#[test]
fn q01_reads_admitted_serving_spans_and_hydrates_paraphrase_outside_lexical_head() {
    let (fixture, coordinator, handle, _, _, _) = environment();
    let read: SignalReadResult = coordinator.query_arctic_signal(&handle, &fixture.query,
        &Filter::All(vec![]), 16, None).expect("public Q01 direct Arctic read");
    assert_eq!(read.result_kind, "sources");
    assert_eq!(read.read_receipt.availability, "available");
    assert_eq!(read.read_receipt.resolved_model_id.as_deref(), Some(MODEL_ID));
    assert_eq!(read.read_receipt.representation.as_deref(), Some("arctic-int8-span"));
    let worker = read.items.iter().find(|item| item.content.contains("lease watcher"))
        .expect("semantic paraphrase is hydrated from its source");
    let worker_rank = read.items.iter().position(|item| item.id == worker.id).unwrap();
    let decoy_id = read.items.iter().find(|item| item.content.contains("compiler deployment"))
        .map(|item| item.id.as_str()).expect("exact-query lexical decoy is in the read");
    let decoy_rank = read.items.iter().position(|item| item.id == decoy_id).unwrap();
    assert!(worker_rank < decoy_rank, "stored-span semantics rank the paraphrase ahead of the lexical decoy");
    assert!(read.items.iter().all(|item| !item.content.contains("Restricted incident")
        && !item.content.contains("Secret process")), "ineligible current sources are excluded before ranking");
    assert!(read.read_receipt.generation.is_some());
}

#[test]
fn q04_returns_centroid_suggestions_with_authorized_representative_sources() {
    let (fixture, coordinator, handle, _, _, _) = environment();
    let build = coordinator.rebuild_container_centroids(&handle, NOW / 1000, 10_000)
        .expect("rebuild current container centroids");
    assert!(build.published >= 3, "eligible room and wing folds are published");
    let read = coordinator.query_container_signal(&handle, &fixture.query,
        &Filter::All(vec![]), 8, None).expect("public Q04 container read");
    assert_eq!(read.result_kind, "containers");
    assert_eq!(read.read_receipt.availability, "available");
    assert_eq!(read.read_receipt.resolved_model_id.as_deref(), Some(MODEL_ID));
    let expected_generation = build.span_generation.to_string();
    assert_eq!(read.read_receipt.generation.as_deref(), Some(expected_generation.as_str()),
        "container suggestions use the active span generation");
    assert!(read.items.iter().all(|item| item.container.is_some()));
    let evidence: Vec<_> = read.items.iter().filter_map(|item| item.container.as_ref()).collect();
    assert!(evidence.iter().any(|item| item.distinct_source_count == 3 && item.span_count == 7),
        "recovery room reports three admitted sources and seven spans");
    assert!(evidence.iter().any(|item| item.distinct_source_count == 4 && item.span_count == 5),
        "operations room reports four sources and five spans");
    assert!(evidence.iter().any(|item| item.distinct_source_count == 9 && item.span_count == 18),
        "wing fold combines room sums and span counts");
    assert!(evidence.iter().all(|item| item.distinct_source_count != 2),
        "six spans from two sources stay below the publication floor");
    let representatives: Vec<_> = evidence.iter().flat_map(|item| item.representative_sources.iter()).collect();
    assert!(read.items.iter().any(|item| item.container.as_ref().is_some_and(|meta|
        meta.distinct_source_count == 3 && meta.span_count == 7
            && meta.representative_sources.iter().any(|source| source.content.contains("lease watcher")))),
        "the recovery container carries its representative memory");
    let recovery_rank = read.items.iter().position(|item| item.container.as_ref()
        .is_some_and(|meta| meta.distinct_source_count == 3 && meta.span_count == 7)).unwrap();
    let operations_rank = read.items.iter().position(|item| item.container.as_ref()
        .is_some_and(|meta| meta.distinct_source_count == 4 && meta.span_count == 5)).unwrap();
    assert!(recovery_rank < operations_rank,
        "the recovery room is more relevant than the operations room centroid");
    assert!(representatives.iter().all(|item| !item.content.contains("Restricted incident")
        && !item.content.contains("Secret process")));
}
