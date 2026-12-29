use super::super::*;
use super::owed_settle_fakes::{CountingBasis, SettleGate};
use crate::{
    content::CorpusContentStore as _, CorpusContentChange, CorpusContentConfiguration, CorpusDocumentStore, CorpusIndexUnitPolicy,
    CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::test_support::{FaultCell, FaultingStorage};
use persistence_kit::{Storage, StorageError};
use queuekit::QueueClaimGate;

const NOW: i64 = 1_700_000_000_000;

pub(super) struct OwedSettleFixture {
    pub(super) engine: Arc<CorpusContentEngine>,
    queue: ContentQueue,
    completions: ContentTerminalCompletions,
    basis_reads: FaultCell,
    pub(super) pending_publish: bool,
    pub(super) busy_backoff: Option<Duration>,
    pub(super) settle_owed_at: Option<i64>,
}

impl OwedSettleFixture {
    pub(super) fn pass(&mut self) -> ContentPassEnd {
        content_drain_pass(
            &self.engine, &self.queue, &self.completions, &mut self.pending_publish, &mut self.busy_backoff,
            &mut self.settle_owed_at, None,
        )
    }

    pub(super) fn fail_basis_reads(&self, underlying: &str) {
        self.basis_reads.arm(StorageError::BackendError { underlying: underlying.to_string() });
    }

    pub(super) fn clear_basis_reads(&self) {
        self.basis_reads.disarm();
    }

    pub(super) fn busy_watermark(&self) -> u64 {
        self.engine.drain_busy_failure.load(Ordering::Acquire)
    }

    pub(super) fn progress(&self) -> u64 {
        self.engine.drain_progress.load(Ordering::Acquire)
    }
}

pub(super) fn owed_settle_fixture() -> OwedSettleFixture {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    crate::schema_profile::test_profile_store::migrate_standalone_profile(base.as_ref(), false);
    let basis_reads = FaultCell::for_table("corpus_provider_basis_meta");
    let storage: Arc<dyn Storage> = Arc::new(FaultingStorage::new(base, basis_reads.clone()));
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    source.put("harbour ferry lantern tide", "seed-a", NOW).unwrap();
    source.put("copper forest mountain trail", "seed-b", NOW).unwrap();
    let engine = Arc::new(
        CorpusContentEngine::open(
            Arc::clone(&storage),
            CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent)
                .unwrap(),
            Arc::clone(&source) as Arc<dyn crate::CorpusContentSource>,
            vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(CountingBasis::default()) }],
        )
        .unwrap(),
    );
    engine.reindex(NOW).unwrap();

    let queue_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue: ContentQueue = QueueKit::new(Box::new(PersistenceKitBackend::new(queue_storage)));
    let record = source.put("silver orchard blossoms garden", "grown-c", NOW + 1).unwrap();
    let payload = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert { id: record.id, revision: record.revision, digest: record.digest },
        None,
    );
    queue
        .send(&Job {
            id: JobId("job-grown-c".to_string()),
            stream_id: content_encode_stream_id(),
            submitted_at: queuekit::HLC { physical_time: NOW + 1, logical_count: 0, node_id: 1 },
            priority: 50,
            payload: serde_json::to_vec(&payload).unwrap(),
            extensions: serde_json::Map::new(),
        })
        .unwrap();

    let gate = Arc::new(SettleGate::default());
    let closer = Arc::clone(&gate);
    engine.set_on_encoded(move |_, _, _| closer.closed.store(true, Ordering::SeqCst));
    let claim_gate: Arc<dyn QueueClaimGate> = gate;
    let completions = ContentTerminalCompletions::default();
    let mut pending_publish = false;
    let mut busy_backoff: Option<Duration> = None;
    let mut settle_owed_at: Option<i64> = None;
    let skipped = content_drain_pass(
        &engine, &queue, &completions, &mut pending_publish, &mut busy_backoff, &mut settle_owed_at,
        Some(&claim_gate),
    );
    assert!(matches!(skipped, ContentPassEnd::Spin));
    assert!(settle_owed_at.is_some(), "the gated batch skipped its settle");
    assert!(pending_publish);
    OwedSettleFixture {
        engine, queue, completions, basis_reads, pending_publish, busy_backoff, settle_owed_at,
    }
}
