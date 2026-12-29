use std::collections::BTreeSet;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use corpus_kit::{BasisStore, ContentIndexJob, CorpusContentChange, CorpusContentEngine, CorpusContentStore, CorpusDocumentStore};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, StorageEvent, TableChange};

use super::{open_engine, MODEL, NOW, VERSION};
use crate::claim_gate_stand_in::ClaimGateStandIn;

pub(crate) const WAIT: Duration = Duration::from_secs(30);

pub(crate) struct DrainSettleFixture {
    pub engine: Arc<CorpusContentEngine>,
    pub documents: CorpusDocumentStore,
    pub storage: Arc<dyn Storage>,
    pub gate: Arc<ClaimGateStandIn>,
    basis_commits: mpsc::Receiver<TableChange>,
    _scratch: crate::scratch::ScratchDir,
}

impl DrainSettleFixture {
    pub fn new() -> Self {
        let scratch = crate::scratch::ScratchDir::new("drain-claim-settle");
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
                path: scratch.file("estate.sqlite"), busy_timeout_secs: 5.0,
            },
        )).unwrap());
        let gate = Arc::new(ClaimGateStandIn::default());
        let engine = Arc::new(open_engine(&storage).with_claim_gate(gate.clone()));
        let documents = CorpusDocumentStore::new(Arc::clone(&storage));
        for (id, text) in [
            ("a", "harbour ferry lantern tide anchor vessel quay water"),
            ("b", "copper forest mountain trail river valley meadow sky"),
        ] {
            documents.put(text, id, NOW).unwrap();
        }
        engine.reindex(NOW).unwrap();
        assert_eq!(BasisStore::new(Arc::clone(&storage)).trained_chunk_count(MODEL, VERSION).unwrap(), Some(2));
        let basis_commits = storage.observer()
            .observe("corpus_provider_basis_meta", BTreeSet::from([StorageEvent::Insert, StorageEvent::Update]))
            .unwrap();
        Self { engine, documents, storage, gate, basis_commits, _scratch: scratch }
    }

    pub fn enqueue(&self, id: &str) {
        let record = self.documents.put("silver orchard blossoms garden meadow sunshine petals birds", id, NOW + 1).unwrap();
        let job = ContentIndexJob::from_change(&CorpusContentChange::Upsert {
            id: record.id, revision: record.revision, digest: record.digest,
        }, None);
        self.engine.enqueue_change(&job, NOW + 1_000).unwrap();
    }

    pub fn trained(&self) -> Option<usize> {
        BasisStore::new(Arc::clone(&self.storage)).trained_chunk_count(MODEL, VERSION).unwrap()
    }

    pub fn wait_trained(&self, expected: usize) {
        let deadline = Instant::now() + WAIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            self.basis_commits.recv_timeout(left).unwrap_or_else(|_| panic!("no basis publish committed {expected}"));
            if self.trained() == Some(expected) {
                return;
            }
        }
    }

    pub fn make_owed(&self) {
        let gate = self.gate.clone();
        let (tx, rx) = mpsc::channel();
        self.engine.set_on_encoded(move |_, _, _| { gate.close(); tx.send(()).unwrap(); });
        self.enqueue("c");
        self.gate.open();
        rx.recv_timeout(WAIT).unwrap();
        self.gate.wait_until_drained(|| self.engine.ingest_queue_depth().unwrap());
        self.gate.wait_for_worker_asks(self.gate.worker_asks() + 1, WAIT);
    }
}
