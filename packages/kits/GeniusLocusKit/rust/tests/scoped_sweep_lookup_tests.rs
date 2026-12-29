// codechi:test rit
// scoped_sweep_lookup_tests.rs — a sweep scoped with `among` reads the
// drawers it was given and nothing else.
//
// `sweep_reindex_missing` reports `scanned`, the drawer rows it read. A scoped
// sweep of k drawers in an estate of N must report k (not N) and return jobs
// for exactly the scoped drawers that are missing; the unscoped sweep still
// covers the whole estate.
//
// Swift twin: ScopedSweepLookupTests.swift.

use std::collections::HashSet;
use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

fn frame(content: String) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "scoped-sweep-lookup-tests",
        LatticeAnchor::udc("000"),
        "scoped-sweep-lookup-tests",
        "test-model-v1",
    )
}

#[test]
fn a_scoped_sweep_of_k_drawers_reads_k_rows_and_finds_exactly_the_missing_ones() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage_dyn,
            None,
            OwnerCredentials::new("scoped-sweep-lookup-tests"),
            EstateProvisionParams {
                estate_name: "Scoped Sweep Lookup".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");

    // Six drawers keep the three-ID scope at [2..5] strictly inside the estate,
    // with unscoped rows on both sides; none is indexed or queued yet.
    let n = 6;
    let written = coord
        .capture_batch(
            &handle,
            (0..n)
                .map(|i| frame(format!("Scoped sweep drawer number {i} about alloy batch {}.", i * 7)))
                .collect(),
            NOW,
        )
        .expect("row-only capture");
    let mut sorted: Vec<String> = written.iter().map(|d| d.id.clone()).collect();
    sorted.sort();
    let all: HashSet<String> = sorted.iter().cloned().collect();
    // Three scoped drawers, plus one ID that names no drawer at all.
    let scope: HashSet<String> = sorted[2..5].iter().cloned().collect();
    let mut scope_with_absent = scope.clone();
    scope_with_absent.insert(Uuid::new_v4().to_string());

    // Index one scoped drawer so the sweep must skip it by its index state.
    let indexed = sorted[3].clone();
    let just_indexed: HashSet<String> = [indexed.clone()].into_iter().collect();
    let (corpus, jobs, _, _) = coord
        .sweep_reindex_missing(&handle, Some(&just_indexed), NOW)
        .expect("sweep")
        .expect("corpus registered");
    corpus.enqueue_change_batch(&jobs).expect("enqueue");
    coord.await_encode_drain(&handle).expect("drain");

    let (_, jobs, indexed_count, scanned) = coord
        .sweep_reindex_missing(&handle, Some(&scope_with_absent), NOW)
        .expect("scoped sweep")
        .expect("corpus registered");
    let job_ids: HashSet<String> = jobs.iter().map(|(job, _)| job.content_id.clone()).collect();
    assert_eq!(scanned, scope.len(), "reads the k scoped rows, not the {n}-drawer estate");
    let expected: HashSet<String> = scope.difference(&just_indexed).cloned().collect();
    assert_eq!(job_ids, expected, "finds exactly the scoped drawers that are missing");

    // The unscoped sweep still walks the whole estate.
    let (_, jobs, unscoped_indexed_count, scanned) = coord
        .sweep_reindex_missing(&handle, None, NOW)
        .expect("unscoped sweep")
        .expect("corpus registered");
    let job_ids: HashSet<String> = jobs.iter().map(|(job, _)| job.content_id.clone()).collect();
    assert_eq!(indexed_count, unscoped_indexed_count, "both paths report the same indexed total");
    assert!(scanned >= n);
    assert!(all.difference(&just_indexed).all(|id| job_ids.contains(id)));
    assert!(!job_ids.contains(&indexed));
}
