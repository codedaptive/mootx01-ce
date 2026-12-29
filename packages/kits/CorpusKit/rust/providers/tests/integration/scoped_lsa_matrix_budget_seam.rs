//! The scoped LSA cell budget, set through the crate-root test seam, decides a real
//! `ScopedLsaIndex::build_wing_lsa` over in-memory storage. The cohort has 3
//! documents and 4 distinct keyword tokens (alpha, beta, gamma, delta): a 12-cell
//! matrix, refused with a budget of 11 and built with a budget of 12.
use std::sync::Arc;

use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit::provider_coverage_store::CorpusProviderCoverageStore;
use corpus_kit_providers::{with_scoped_lsa_max_cells_on_this_thread, ScopedBuildReport,
    ScopedBuildRequest, ScopedLsaDocument, ScopedLsaIndex};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::VectorStore;
use uuid::Uuid;

/// ScopedModelID accepts only a UUID wing id.
const WING: &str = "5a1e0c3e-7f4b-4c1a-9d2e-0b6f1a2c3d41";

fn index() -> ScopedLsaIndex {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory)));
    let vectors = Arc::new(VectorStore::open(storage.clone()).unwrap());
    storage.migrate(&BasisStore::schema_declaration()).unwrap();
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();
    storage.migrate(&CorpusProviderCoverageStore::schema_declaration()).unwrap();
    ScopedLsaIndex::new(storage, vectors)
}

fn build(cells: usize) -> ScopedBuildReport {
    let cohort: Vec<ScopedLsaDocument> = ["alpha beta gamma", "beta gamma delta", "alpha delta"]
        .iter().enumerate().map(|(n, text)| ScopedLsaDocument {
            id: format!("doc-{n}"), revision: 1, digest: format!("digest-{n}"), text: (*text).into(),
        }).collect();
    let request = ScopedBuildRequest {
        wing_id: WING.into(), membership_revision: "m1".into(), max_documents: 100,
        now_millis: 1_790_000_000_000,
    };
    with_scoped_lsa_max_cells_on_this_thread(cells, || {
        index().build_wing_lsa(&request, &cohort, || Ok(true)).unwrap()
    })
}

#[test]
fn build_refused_when_the_matrix_exceeds_the_scoped_budget() {
    let report = build(11);
    assert!(!report.completed);
    assert_eq!(report.reason.as_deref(), Some("full_vocabulary_matrix_budget"));
    assert_eq!(report.covered, 0);
}

#[test]
fn build_completes_when_the_matrix_meets_the_scoped_budget() {
    let report = build(12);
    assert!(report.completed);
    assert_ne!(report.reason.as_deref(), Some("full_vocabulary_matrix_budget"));
}
