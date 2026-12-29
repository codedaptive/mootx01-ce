// support.rs: the shared setup of the corpus_ingest_queue unit tests: the SQLite ingest fixture,
// the raw clock-top seed row, the on_encoded recorder and the preparation probe. Over 150 lines
// because the tests of one folder share one setup file.

use super::*;

/// Writes the raw top row: one chunks row through the storage's row store with
/// physical_time = i64::MAX and logical_count = i32::MAX. It is the test seam for a chunk clock
/// at the top: a Corpus opened over this storage seeds from the row, and its next stamp needs
/// physical time past i64::MAX. The packed hlc column holds an ordinary valid value.
fn write_raw_top_row(storage: &Arc<dyn persistence_kit::Storage>) {
    crate::bundle_store::BundleStore::open(Arc::clone(storage)).expect("chunks schema");
    let mut values: std::collections::BTreeMap<String, persistence_kit::TypedValue> =
        std::collections::BTreeMap::new();
    values.insert("id".into(), persistence_kit::TypedValue::Uuid(uuid::Uuid::new_v4()));
    values.insert("source_id".into(), persistence_kit::TypedValue::Text("raw-top".into()));
    values.insert("start_offset".into(), persistence_kit::TypedValue::Int(0));
    values.insert("length".into(), persistence_kit::TypedValue::Int(3));
    values.insert("text".into(), persistence_kit::TypedValue::Text("top".into()));
    values.insert("hlc".into(), persistence_kit::TypedValue::Hlc(HLC::new(1_000, 0, 1)));
    values.insert("physical_time".into(), persistence_kit::TypedValue::Int(i64::MAX));
    values.insert("logical_count".into(), persistence_kit::TypedValue::Int(i64::from(i32::MAX)));
    values.insert("node_id".into(), persistence_kit::TypedValue::Int(1));
    values.insert("metadata".into(), persistence_kit::TypedValue::Json(b"{}".to_vec()));
    values.insert("created_at".into(), persistence_kit::TypedValue::Timestamp(0));
    values.insert("ext".into(), persistence_kit::TypedValue::Null);
    storage.row_store().insert("chunks", values).expect("write the raw top row");
}

/// A mounted Corpus over a fresh SQLite estate, optionally seeded at the true clock top.
/// Peer leases on both streams keep the drain workers standing by, so the test's explicit drain
/// is the only drainer. Dropping the fixture tears the queue down and releases the leases.
pub(super) struct IngestFixture {
    // Fields drop in declaration order: the corpus and storage close before the leases and the
    // scratch directory are removed.
    pub(super) corpus: Arc<Corpus>,
    storage: Arc<dyn persistence_kit::Storage>,
    _leases: Vec<DrainLease>,
    _scratch: crate::test_scratch::ScratchDir,
}

impl IngestFixture {
    pub(super) fn new(tag: &str, at_top: bool) -> Self {
        Self::with_peer_leases(tag, at_top, true)
    }

    pub(super) fn with_live_drainer(tag: &str) -> Self {
        Self::with_peer_leases(tag, false, false)
    }

    fn with_peer_leases(tag: &str, at_top: bool, hold_leases: bool) -> Self {
        use persistence_kit::EstateConfiguration;

        let scratch = crate::test_scratch::ScratchDir::new(tag);
        let path = scratch.file("estate.sqlite3");
        let estate_dir = std::path::Path::new(&path).parent().expect("estate parent").to_path_buf();
        let peer = format!("pid-{}-{tag}-peer", std::process::id());
        let leases: Vec<DrainLease> = ["encode", "import"].into_iter().filter(|_| hold_leases).map(|stream| {
            let lease = DrainLease::new(&estate_dir, stream, peer.clone());
            assert!(lease.try_acquire(1e20));
            lease
        }).collect();
        let storage: Arc<dyn persistence_kit::Storage> = Arc::new(
            SqliteStorage::new(EstateConfiguration::new(
                uuid::Uuid::new_v4(),
                BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
            )).expect("open sqlite"),
        );
        if at_top {
            write_raw_top_row(&storage);
        }
        let corpus = Arc::new(
            Corpus::open(Arc::clone(&storage), crate::EmbeddingModelConfig::Deterministic).expect("open corpus"),
        );
        corpus.mount_ingest_queue().expect("mount ingest queue");
        Self { corpus, storage, _leases: leases, _scratch: scratch }
    }

    /// The estate's persisted chunks, including the raw seed row when one was installed.
    pub(super) fn chunk_count(&self) -> usize {
        crate::bundle_store::BundleStore::open(Arc::clone(&self.storage))
            .expect("bundle store")
            .count(None)
            .expect("count chunks")
    }

    pub(super) fn queue(&self) -> Arc<IngestQueue> {
        Arc::clone(&self.corpus.ingest_queue.lock().expect("queue state")
            .as_ref().expect("mounted queue").queue)
    }

    pub(super) fn drain_import_once(&self) -> usize {
        self.corpus.drain_import_with_queue(&self.queue()).expect("import drain pass")
    }

    /// Read the persisted terminal signals, not merely the count of completed jobs.
    pub(super) fn terminal_statuses(&self, stream: &StreamId) -> Vec<String> {
        use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

        let storage = SqliteStorage::new(self.storage.configuration()
            .queue_sibling("queue.sqlite").expect("queue config")).expect("open queue read");
        // A fresh instance reads only the tables declared on it: open QueueKit's
        // schema on this connection before reading `queuekit_jobs`.
        PersistenceKitBackend::open_schema(&storage).expect("open queue schema");
        let predicate = StoragePredicate::Eq(
            Column::new("queuekit_jobs", "stream_id"),
            TypedValue::Text(stream.0.clone()),
        );
        let rows = storage.row_store().query("queuekit_jobs", Some(&predicate), &[], None, None)
            .expect("read queue terminal signals");
        let mut statuses: Vec<String> = rows.iter().map(|row| {
            assert_eq!(row.get("status"), Some(&TypedValue::Text("done".into())));
            match row.get("signal_status") {
                Some(TypedValue::Text(status)) => status.clone(),
                other => panic!("job has no terminal signal: {other:?}"),
            }
        }).collect();
        statuses.sort();
        statuses
    }
}

impl Drop for IngestFixture {
    fn drop(&mut self) {
        self.corpus.drop_ingest_queue();
        for lease in &self._leases {
            lease.release();
        }
    }
}

type EncodedCalls = Arc<std::sync::Mutex<Vec<(Vec<String>, usize)>>>;

pub(super) fn record_encoded_calls(fixture: &IngestFixture) -> EncodedCalls {
    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = Arc::clone(&calls);
    let queue = fixture.queue();
    fixture.corpus.set_on_encoded(move |ids, _instant| {
        let in_flight = queue.in_flight_count_for_stream(&encode_stream_id())
            .expect("encode in-flight count");
        recorded.lock().expect("encoded calls").push((ids.to_vec(), in_flight));
    });
    calls
}

pub(super) fn assert_callback_before_replies(calls: &EncodedCalls, claimed: usize, decodable: usize) {
    let calls = calls.lock().expect("encoded calls");
    assert_eq!(calls.len(), 1, "one callback per drain pass");
    for (ids, in_flight) in calls.iter() {
        assert!(!ids.is_empty(), "the callback reports decodable sources");
        assert_eq!(ids.len(), decodable);
        assert_eq!(*in_flight, claimed, "on_encoded must run before any terminal reply in the pass");
        assert!(*in_flight > 0, "on_encoded must observe the claimed jobs in flight");
    }
}

/// Unit-test-only structured refusal/observation, scoped to the explicit drainer's thread.
/// Clearing it restores the healthy clock without resetting any production state.
pub(super) struct IngestAttemptProbe;

impl IngestAttemptProbe {
    pub(super) fn new(hook: impl Fn(&str) -> CorpusKitResult<()> + 'static) -> Self {
        INGEST_ATTEMPT_HOOK.with(|slot| {
            assert!(slot.borrow().is_none(), "one preparation probe per test thread");
            *slot.borrow_mut() = Some(Box::new(hook));
        });
        Self
    }
}

impl Drop for IngestAttemptProbe {
    fn drop(&mut self) {
        INGEST_ATTEMPT_HOOK.with(|slot| *slot.borrow_mut() = None);
    }
}

/// Queue a real permanent refusal over a healthy clock, then clear only the hook.
/// A second refused source checks that a successful ingest heals only its own record.
pub(super) fn queued_refusal_on_healthy_clock(tag: &str) -> IngestFixture {
    let fixture = IngestFixture::new(tag, false);
    let probe = IngestAttemptProbe::new(|_| Err(CorpusKitError::CounterExhausted));
    for source in ["doc-heal", "doc-still-refused"] {
        fixture.corpus.enqueue_ingest("A document waiting for a healthy retry.", source, 1_000)
            .expect("enqueue refusal");
    }
    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain refusals"), 2);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["blocked", "blocked"]);
    assert_eq!(fixture.corpus.ingest_refused_content().expect("refusals"), BTreeMap::from([
        ("doc-heal".into(), CorpusKitError::CounterExhausted),
        ("doc-still-refused".into(), CorpusKitError::CounterExhausted),
    ]));
    assert_eq!(fixture.chunk_count(), 0);
    drop(probe);
    fixture
}

pub(super) fn assert_only_unretried_source_is_refused(fixture: &IngestFixture) {
    assert_eq!(fixture.corpus.ingest_refused_content().expect("healed refusals"),
        BTreeMap::from([("doc-still-refused".into(), CorpusKitError::CounterExhausted)]));
}
