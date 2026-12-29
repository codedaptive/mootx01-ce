use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_queue::{DutyKind, RetrainBasisReason};
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::{estate_database_classifier, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{BackendConfiguration, SqliteStorage, Storage};
use queuekit::{PersistenceKitBackend, QueueKit, StreamId};

use crate::scratch::ScratchDir;

const NOW: i64 = 1_750_000_001_000;
const KIND: DutyKind = DutyKind::RetrainBasis;

fn provision(scratch: &ScratchDir, models: Vec<EmbeddingModelConfig>) -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let path = scratch.file("estate.sqlite");
    let token = estate_database_classifier::sqlite_file(std::path::Path::new(&path)).unwrap().unwrap();
    let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap();
    let storage = store.storage().unwrap();
    let store: Arc<dyn DrawerStore> = Arc::new(store);
    let mut coord = EstateCoordinator::new();
    let handle = coord.provision(token, store, Arc::clone(&storage), None,
        OwnerCredentials::new("provider-train-owed"), EstateProvisionParams {
            estate_name: "Provider Train".into(), kind: EstateKind::Glk,
            zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".into(),
            sync_mode: SyncMode::None, lifetime: EstateLifetime::Ephemeral,
        }, models).unwrap();
    (coord, handle, storage)
}

fn queue_storage(storage: &Arc<dyn Storage>) -> Arc<dyn Storage> {
    let config = storage.configuration().queue_sibling("queue.sqlite").unwrap();
    let queue: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
    PersistenceKitBackend::open_schema(queue.as_ref()).unwrap();
    queue
}

fn hide_queue_jobs(storage: &Arc<dyn Storage>) {
    let queue = queue_storage(storage);
    let BackendConfiguration::Sqlite { path, .. } = &queue.configuration().backend else { panic!("SQLite queue") };
    let raw = persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    raw.execute_batch("ALTER TABLE queuekit_jobs RENAME TO hidden_queuekit_jobs").unwrap();
}

#[test]
fn retrain_debt_counts_provider_train_owed() {
    for (case, basis, provider, expected) in [
        ("neither", false, false, 0),
        ("provider only", false, true, 1),
        ("basis only", true, false, 1),
        ("both", true, true, 1),
    ] {
        let scratch = ScratchDir::new("provider-debt");
        let (mut coord, handle, _) = provision(&scratch, vec![EmbeddingModelConfig::Deterministic]);
        let initial = coord.corpus_handle(&handle).unwrap();
        if !provider {
            assert!(initial.run_provider_train_duty(NOW).unwrap(), "{case}");
        }
        if basis {
            let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, corpus_kit_providers::default_ensemble());
            crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
        }
        let corpus = coord.corpus_handle(&handle).unwrap();
        assert_eq!(corpus.basis_retrain_owed().unwrap(), basis, "{case}: basis precondition");
        assert_eq!(corpus.provider_train_owed().unwrap(), provider, "{case}: provider precondition");
        assert_eq!(coord.duty_debt_at(&handle, KIND, NOW).unwrap(), expected, "{case}");
    }
}

#[test]
fn removal_only_owed_job_is_drained() {
    let scratch = ScratchDir::new("provider-drain");
    let (mut coord, handle, _) = provision(&scratch, vec![EmbeddingModelConfig::Deterministic]);
    let corpus = coord.corpus_handle(&handle).unwrap();
    assert!(!corpus.basis_retrain_owed().unwrap());
    assert!(corpus.provider_train_owed().unwrap());
    let reindex_reports = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&reindex_reports);
    coord.set_rebuild_progress_observer(&handle, Some(Arc::new(move |_| { seen.fetch_add(1, Ordering::SeqCst); })));
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    let report = coord.drain_duty(&handle, KIND, NOW).unwrap();
    assert_eq!(report.units_paid, 1);
    assert!(!corpus.provider_train_owed().unwrap());
    assert!(!corpus.run_provider_train_duty(NOW + 1_000).unwrap());
    assert_eq!(reindex_reports.load(Ordering::SeqCst), 0);
}

#[test]
fn failed_owed_read_surfaces_as_error() {
    let scratch = ScratchDir::new("provider-read-error");
    let (mut coord, handle, storage) = provision(&scratch, vec![EmbeddingModelConfig::Deterministic]);
    let corpus = coord.corpus_handle(&handle).unwrap();
    assert!(corpus.provider_train_owed().unwrap());
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    hide_queue_jobs(&storage);
    assert!(corpus.provider_train_owed().is_err());
    let Err(genius_locus_kit::GeniusLocusKitError::UnderlyingEstateFailure { reason }) = coord.duty_debt_at(&handle, KIND, NOW)
    else { panic!("expected a wrapped retrain debt failure") };
    assert!(reason.starts_with("duty retrain-basis: retrain debt: verb 'providerTrainOwed' failed in underlying estate: "), "{reason}");
    assert!(coord.drain_duty(&handle, KIND, NOW).is_err());
}

#[test]
fn failed_basis_owed_read_surfaces_as_error() {
    let scratch = ScratchDir::new("basis-read-error");
    let (mut coord, handle, storage) = provision(&scratch, vec![EmbeddingModelConfig::Deterministic]);
    crate::duty_stream_support::corpus(&mut coord, &handle, 8);
    assert!(coord.reindex_corpus(&handle, NOW).unwrap());
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    let BackendConfiguration::Sqlite { path, .. } = &storage.configuration().backend else { panic!("SQLite estate") };
    let raw = persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    raw.execute_batch("ALTER TABLE corpus_provider_basis_meta RENAME TO hidden_corpus_provider_basis_meta").unwrap();
    assert!(coord.basis_retrain_owed(&handle).is_err());
    let Err(genius_locus_kit::GeniusLocusKitError::UnderlyingEstateFailure { reason }) = coord.drain_duty(&handle, KIND, NOW)
    else { panic!("expected a wrapped retrain debt failure") };
    assert!(reason.starts_with("duty retrain-basis: retrain debt: "), "{reason}");
}

#[test]
fn failed_provider_owed_read_fails_the_drain_status() {
    let scratch = ScratchDir::new("provider-status-error");
    let (mut coord, handle, storage) = provision(&scratch, vec![EmbeddingModelConfig::Deterministic]);
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    crate::attached_corpus::register_attached(&mut coord, &handle, Arc::clone(&corpus));
    assert!(coord.drain_statuses_at(&handle, NOW).is_ok());
    hide_queue_jobs(&storage);
    assert!(corpus.ingest_queue_depth().is_ok());
    assert!(!coord.basis_retrain_owed(&handle).unwrap());
    let error = coord.drain_statuses_at(&handle, NOW).unwrap_err().to_string();
    assert!(error.contains("providerTrainOwed"), "{error}");
}

#[test]
fn empty_pass_backs_off() {
    let scratch = ScratchDir::new("provider-claimed");
    let (mut coord, handle, storage) = provision(&scratch, vec![EmbeddingModelConfig::Deterministic]);
    let corpus = coord.corpus_handle(&handle).unwrap();
    assert!(!corpus.basis_retrain_owed().unwrap());
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    let queue = QueueKit::new(PersistenceKitBackend::new(queue_storage(&storage)));
    let claimed = queue.drain_for_stream(&StreamId("corpus-provider-train".into()), 1, 1_750_000_001.0).unwrap();
    assert_eq!(claimed.len(), 1);
    assert!(corpus.provider_train_owed().unwrap());
    let report = coord.drain_duty(&handle, KIND, NOW).unwrap();
    assert_eq!((report.jobs_run, report.units_paid), (1, 0));
    assert!(corpus.provider_train_owed().unwrap());
    coord.enqueue_owed_duties(&handle, NOW + 59_000).unwrap();
    assert!(coord.claim_duty_jobs(&handle, KIND, NOW + 59_000).unwrap().is_empty());
    coord.enqueue_owed_duties(&handle, NOW + 60_000).unwrap();
    assert_eq!(coord.claim_duty_jobs(&handle, KIND, NOW + 60_000).unwrap().len(), 1);
}

#[test]
fn completed_retrain_keeps_claimed_provider_train_owed() {
    let scratch = ScratchDir::new("provider-claimed-retrain");
    let (mut coord, handle, storage) = provision(&scratch, vec![EmbeddingModelConfig::Deterministic]);
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, corpus_kit_providers::default_ensemble());
    crate::attached_corpus::register_attached(&mut coord, &handle, Arc::clone(&corpus));
    let queue = QueueKit::new(PersistenceKitBackend::new(queue_storage(&storage)));
    let claimed = queue.drain_for_stream(&StreamId("corpus-provider-train".into()), 1, 1_750_000_001.0).unwrap();
    assert_eq!(claimed.len(), 1);
    assert!(corpus.basis_retrain_owed().unwrap());
    assert!(corpus.provider_train_owed().unwrap());
    for _ in 0..2 {
        assert_eq!(coord.duty_debt_at(&handle, KIND, NOW).unwrap(), 1);
    }
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap());
    assert_eq!(coord.drain_duty(&handle, KIND, NOW).unwrap().units_paid, 1);
    assert!(!corpus.basis_retrain_owed().unwrap());
    assert_eq!(coord.duty_debt_at(&handle, KIND, NOW).unwrap(), 1);
}
