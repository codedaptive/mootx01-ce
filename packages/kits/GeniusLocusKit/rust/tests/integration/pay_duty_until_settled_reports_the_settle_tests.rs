use std::sync::Arc;
use std::time::{Duration, Instant};

use corpus_kit::{EmbeddingModelConfig, RetrainingBudget};
use genius_locus_kit::brain::duty_queue::{DutyKind, DutyRetrainOutcome, RetrainBasisReason};
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::intake::set_facts_backfill_page_size_for_testing;
use genius_locus_kit::{estate_database_classifier, EstateCoordinator};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

use crate::attached_corpus::{attached_corpus, register_attached};
use crate::scratch::ScratchDir;

#[test]
fn pay_duty_until_settled_reports_the_settle() {
    let rows = [
        ("completed", true, false, false, DutyRetrainOutcome::Completed, 1, 1),
        ("degraded", true, true, false, DutyRetrainOutcome::Degraded, 0, 1),
        ("provider only", false, false, false, DutyRetrainOutcome::NoRetrainRan, 1, 1),
        ("wing lexicon", false, false, true, DutyRetrainOutcome::NoRetrainRan, 1, 1),
    ];
    let mut failures = Vec::new();
    for (case, basis, degraded, wing, outcome, units, jobs) in rows {
        let result = std::panic::catch_unwind(|| {
            let scratch = ScratchDir::new("pay-duty-settle-report");
            let mut coord = EstateCoordinator::new();
            let now = if wing { 1_790_000_100_000 } else { 1_750_000_001_000 };
            let handle = if wing {
                let storage = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
                    Uuid::new_v4(), BackendConfiguration::InMemory)));
                let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(
                    Arc::clone(&storage), now, None).unwrap());
                let handle = coord.open(store, OwnerCredentials::new("lexicon-settle-owner"), 0, 100).unwrap();
                let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
                storage.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
                register_attached(&mut coord, &handle, Arc::clone(&corpus));
                for text in ["the api timeout is thirty seconds", "the api retries twice on timeout",
                    "grocery list apples and oranges", "the retry policy waits one second"] {
                    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "lexicon-settle-tests",
                        LatticeAnchor::udc("000"), "lexicon-settle-tests", "test-model-v1");
                    frame.wing = Some("First".into());
                    let drawer = coord.capture(&handle, frame, now).unwrap();
                    assert!(corpus.index_content(&drawer.id, now).unwrap(), "{case}");
                }
                handle
            } else {
                let path = scratch.file("estate.sqlite");
                let token = estate_database_classifier::sqlite_file(std::path::Path::new(&path)).unwrap().unwrap();
                let store = SqliteDrawerStore::from_path(&path, now, None, 5.0).unwrap();
                let storage = store.storage().unwrap();
                let store: Arc<dyn DrawerStore> = Arc::new(store);
                let handle = coord.provision(token, store, storage, None, OwnerCredentials::new("provider-train-duty"),
                    EstateProvisionParams { estate_name: "Provider train".into(), kind: EstateKind::Glk,
                        zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".into(),
                        sync_mode: SyncMode::None, lifetime: EstateLifetime::Ephemeral },
                    vec![EmbeddingModelConfig::Deterministic]).unwrap();
                if basis {
                    let corpus = attached_corpus(&coord, &handle, corpus_kit_providers::default_ensemble());
                    register_attached(&mut coord, &handle, corpus);
                }
                if degraded {
                    coord.set_retraining_budget_override(Some(RetrainingBudget::new(
                        1, 1, Some(Instant::now() - Duration::from_secs(1)))));
                }
                assert_eq!(coord.basis_retrain_owed(&handle).unwrap(), basis, "{case}");
                handle
            };
            let kind = if wing { DutyKind::WingLexicon } else { DutyKind::RetrainBasis };
            if !wing {
                assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, now).unwrap(), "{case}");
            }
            let report = coord.pay_duty_until_settled(&handle, kind, now).unwrap();
            assert_eq!((report.retrain_outcome, report.units_paid, report.jobs_run), (outcome, units, jobs), "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn pay_duty_until_settled_reports_multiple_passes() {
    let now = 1_790_000_300_000;
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(now, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("facts-pages"), 0, 100).unwrap();
    for content in ["Sanjay loves painting in Brazil and runs marathons in Rio.",
        "Priya reviewed the Geneva contract with Sarah.",
        "Maria manages the Falcon deployment in London.",
        "Tomas visited Berlin with Anna last spring.",
        "Kenji leads the Orion project in Tokyo."] {
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, "facts-pages",
            LatticeAnchor::udc("000"), "facts-pages", "test-v1");
        let drawer = coord.capture(&handle, frame, now).unwrap();
        let estate = coord.estate_for(&handle).unwrap();
        assert!(estate.drawer_by_id(&drawer.id).unwrap().unwrap().ssc_facts.is_some(), "fixture content anchors facts: {content}");
        estate.set_ssc_facts_at(&drawer.id, None, now).unwrap();
    }
    set_facts_backfill_page_size_for_testing(Some(2));
    assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, now).unwrap());
    let first = coord.drain_duty(&handle, DutyKind::FactsBackfill, now).unwrap();
    assert_eq!(first.units_paid, 2);
    let report = coord.pay_duty_until_settled(&handle, DutyKind::FactsBackfill, now).unwrap();
    set_facts_backfill_page_size_for_testing(None);
    assert!(report.made_progress);
    assert_eq!(report.remaining_debt, 0);
    assert_eq!((report.units_paid, report.jobs_run, report.retrain_outcome),
        (3, 2, DutyRetrainOutcome::NoRetrainRan));
}
