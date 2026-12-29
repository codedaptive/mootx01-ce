// Sync-engine-state fixtures: the probes, observed engines and row readers the unit test files of
// this folder use (fixtures.rs holds the ones the integration program shares).
// Past 150 lines: the fixtures the unit test files of this folder share; one setup file keeps them in one place.
use super::*;

/// A test double for the composition pull. Caller precondition: `CorpusKitSync::pull` calls this
/// engine's `pull` before the corpus cleanup, and the double counts that call and returns a fixed
/// receipt. It is not a transport; the real transports run in the transport gates.
pub(crate) struct PullProbe {
    pub(crate) pulls: Arc<AtomicUsize>,
}

/// The receipt the pull probe returns: distinct values, so a composition that replaces it is caught.
pub(crate) fn probe_receipt() -> SyncReceipt {
    SyncReceipt { pushed: 2, pulled: 3, conflicts: 1, timestamp_secs: 7 }
}

impl SyncEngine for PullProbe {
    fn enable(&mut self, _manifest: SyncManifest, _storage: Arc<dyn Storage>) -> SyncResult<()> {
        Ok(())
    }

    fn disable(&mut self) -> SyncResult<()> {
        Ok(())
    }

    fn push(&mut self) -> SyncResult<SyncReceipt> {
        Ok(probe_receipt())
    }

    fn pull(&mut self) -> SyncResult<SyncReceipt> {
        self.pulls.fetch_add(1, Ordering::SeqCst);
        Ok(probe_receipt())
    }

    fn subscribe(&mut self) -> Receiver<SyncEvent> {
        std::sync::mpsc::channel().1
    }

    fn state(&self) -> SyncState {
        SyncState::Disabled
    }
}

/// The shared identity fixture, read and parsed. The Swift writer owns the file; this port only
/// reads it. Its expected values are pinned literals.
pub(crate) fn identity_fixture() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/SharedVectors/corpus_erasure_identity_vectors.json");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read the shared identity fixture {path}: {e}"));
    serde_json::from_str(&text).expect("the fixture is JSON")
}

pub(crate) fn vector_int(vector: &serde_json::Value, field: &str) -> i64 {
    vector[field].as_i64().unwrap_or_else(|| panic!("{field} is an integer"))
}

pub(crate) fn vector_str<'a>(vector: &'a serde_json::Value, field: &str) -> &'a str {
    vector[field].as_str().unwrap_or_else(|| panic!("{field} is a string"))
}

/// The optional erasure frontier of a chunk vector: `None` when the case's frontier is null.
pub(crate) fn vector_frontier_opt(vector: &serde_json::Value) -> Option<HLC> {
    let frontier = &vector["frontier"];
    if frontier.is_null() {
        return None;
    }
    Some(HLC {
        physical_time: vector_int(frontier, "physical_time"),
        logical_count: i32::try_from(vector_int(frontier, "logical_count")).expect("logical_count fits i32"),
        node_id: i32::try_from(vector_int(frontier, "node_id")).expect("node_id fits i32"),
    })
}

/// The stamp of an erasure vector (`physical_time`, `logical_count`, `node_id`).
pub(crate) fn vector_stamp(vector: &serde_json::Value) -> HLC {
    HLC {
        physical_time: vector_int(vector, "physical_time"),
        logical_count: i32::try_from(vector_int(vector, "logical_count")).expect("logical_count fits i32"),
        node_id: i32::try_from(vector_int(vector, "node_id")).expect("node_id fits i32"),
    }
}

/// The substrate handles a direct `hybrid_recall::recall` takes, built over the estate storage.
/// Opening them migrates the `iix_*` tables and loads no index, so a read fault armed after this
/// lands on the recall's first keyword load.
pub(crate) struct DirectHandles {
    vector: Arc<VectorStore>,
    bundle: BundleStore,
    inverted: Arc<InvertedIndexStore>,
}

pub(crate) fn direct_handles(storage: &Arc<dyn Storage>, corpus: &Corpus) -> DirectHandles {
    DirectHandles {
        vector: corpus.shared_vector_store(),
        bundle: BundleStore::open(Arc::clone(storage)).expect("open the bundle store"),
        inverted: InvertedIndexStore::open_for_storage(storage).expect("open the inverted index"),
    }
}

/// One direct `hybrid_recall::recall` for `QUERY`, over handles built by the caller.
pub(crate) fn direct_recall_with(corpus: &Corpus, handles: &DirectHandles, limit: usize) -> CorpusKitResult<Vec<ScoredChunk>> {
    let probe = corpus.embed(QUERY).expect("embed the query");
    hybrid_recall::recall(
        &probe,
        QUERY,
        corpus.model_id(),
        limit,
        &handles.vector,
        &handles.inverted,
        &handles.bundle,
        HybridRecallConfiguration::default(),
    )
}

/// The erasure key of source-S at stamp (100, 0, 1), from the shared identity fixture.
pub(crate) const E1_KEY: Uuid = Uuid::from_u128(0x691659ef_2f6e_59c5_8109_aeecb39d7d2f);

/// A real Federation engine behind a counting wrapper. The wrapper arms `arm_after_enable` once,
/// after the real enable returns, so a fault lands on the composition's own later write. Its
/// disable count is every public disable the composition or the test makes.
pub(crate) struct ObservedEngine {
    inner: FederationSyncEngine,
    log: Arc<WriteLog>,
    arm_after_enable: Option<&'static str>,
    pub(crate) disables: usize,
}

impl SyncEngine for ObservedEngine {
    fn enable(&mut self, manifest: SyncManifest, storage: Arc<dyn Storage>) -> SyncResult<()> {
        self.inner.enable(manifest, storage)?;
        if let Some(table) = self.arm_after_enable.take() {
            self.log.arm(table);
        }
        Ok(())
    }

    fn disable(&mut self) -> SyncResult<()> {
        self.disables += 1;
        self.inner.disable()
    }

    fn push(&mut self) -> SyncResult<SyncReceipt> {
        self.inner.push()
    }

    fn pull(&mut self) -> SyncResult<SyncReceipt> {
        self.inner.pull()
    }

    fn subscribe(&mut self) -> Receiver<SyncEvent> {
        self.inner.subscribe()
    }

    fn state(&self) -> SyncState {
        self.inner.state()
    }
}

pub(crate) fn observed_engine(log: &Arc<WriteLog>, arm_after_enable: Option<&'static str>) -> ObservedEngine {
    ObservedEngine { inner: federation_engine(), log: Arc::clone(log), arm_after_enable, disables: 0 }
}

/// The schema-3 erasure record for source-S: what the sender pushes to a schema-2 receiver.
pub(crate) fn future_erasure_record() -> SyncRecord {
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(E1_KEY)),
        ("source_id".to_string(), TypedValue::Text(SOURCE_S.to_string())),
        ("physical_time".to_string(), TypedValue::Int(100)),
        ("logical_count".to_string(), TypedValue::Int(0)),
        ("node_id".to_string(), TypedValue::Int(1)),
    ]);
    SyncRecord::new(
        ERASURE_TABLE,
        SyncEventKind::Insert,
        E1_KEY,
        Some(SyncValueMap::from_typed(values)),
        HLC::new(100, 0, 1),
        3,
        "CorpusKit",
    )
}

/// A receiver on schema 2 holding the schema-3 erasure in its pending-skew queue. A real peer on
/// schema 3 enqueues the record, pushes it, and the receiver pulls it; the receiver is then
/// disabled. The seeding uses public routes only.
pub(crate) fn seeded_receiver(tag: &str) -> Estate {
    let receiver_estate = Estate::open(tag);
    let peer_estate = Estate::open(&format!("{tag}-peer"));
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::clone(&relay));
    receiver
        .enable(CorpusKitSync::manifest(ZONE), Arc::clone(&receiver_estate.storage))
        .expect("enable the schema-2 receiver");
    let mut peer = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::clone(&relay));
    peer.enable(future_manifest(), Arc::clone(&peer_estate.storage)).expect("enable the schema-3 peer");
    peer.pair(&receiver, HyperplaneFamilySpec::new(7)).expect("the peer pairs with the receiver");
    receiver.pair(&peer, HyperplaneFamilySpec::new(7)).expect("the receiver pairs with the peer");
    peer.enqueue(future_erasure_record()).expect("the peer queues the schema-3 erasure");
    peer.push().expect("the peer pushes");
    receiver.pull().expect("the receiver pulls");
    receiver.disable().expect("disable the receiver");
    assert_eq!(held_skew_count(&receiver_estate.storage), 1, "the schema-3 erasure is held for the schema-2 receiver");
    receiver_estate
}

/// Whether the public vector store's `get_vector` finds a vector for chunk `id` under `model`.
/// Presence checks use it; erasure checks use `held_row_count_every_generation`.
pub(crate) fn holds_vector(corpus: &Corpus, id: Uuid, model: &str) -> bool {
    corpus.shared_vector_store().get_vector(&id.to_string(), model).expect("read the vector").is_some()
}

pub(crate) fn held_vector_count(corpus: &Corpus, ids: &[Uuid], model: &str) -> usize {
    ids.iter().filter(|id| holds_vector(corpus, **id, model)).count()
}

/// The lower erasure receipt of the cleanup gate: an erasure of S stamped below the held T_EXPUNGE.
pub(crate) const T_LOW_RECEIPT: i64 = 1_500_000;

/// The re-add of old S's text after the held erasure (the newer chunk's ingest instant).
pub(crate) const T_REINGEST: i64 = 3_000_000;

/// Covered chunk keys. Past 449, one retirement batch is followed by a second batch of one key.
pub(crate) const COVERED_KEYS: usize = 450;

/// The bind counts of the recorded deletes on `table`, in call order.
pub(crate) fn binds_on(deletes: &[(String, usize)], table: &str) -> Vec<usize> {
    deletes.iter().filter(|(name, _)| name.as_str() == table).map(|(_, binds)| *binds).collect()
}

/// The pending-skew rows of `table` whose stored `row_key` text is exactly `row_key`.
pub(crate) fn skew_rows(storage: &Arc<dyn Storage>, table: &str, row_key: &str) -> Vec<BTreeMap<String, TypedValue>> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new(SKEW_TABLE, "table_name"), TypedValue::Text(table.to_string())),
        StoragePredicate::Eq(Column::new(SKEW_TABLE, "row_key"), TypedValue::Text(row_key.to_string())),
    ]);
    storage
        .row_store()
        .query(SKEW_TABLE, Some(&predicate), &[], None, None)
        .expect("read the pending-skew queue")
        .into_iter()
        .map(|row| row.values)
        .collect()
}

/// The tables an erasure transaction writes. A failed erasure leaves each one as it was.
pub(crate) const DURABLE_TABLES: [&str; 6] = [ERASURE_TABLE, CHUNK_TABLE, "corpus_metadata", OUTBOX_TABLE, FENCE_TABLE, SKEW_TABLE];

/// The reason the caller's own block returns when it aborts after its valid receive.
pub(crate) const CALLER_ABORT: &str = "the caller aborts after the valid receive";

/// Every row of each durable table an erasure writes, read on the raw storage and sorted.
pub(crate) fn durable_snapshot(storage: &Arc<dyn Storage>) -> Vec<(&'static str, Vec<BTreeMap<String, TypedValue>>)> {
    DURABLE_TABLES
        .iter()
        .map(|table| {
            let mut rows: Vec<BTreeMap<String, TypedValue>> = storage
                .row_store()
                .query(table, None, &[], None, None)
                .expect("read a durable table")
                .into_iter()
                .map(|row| row.values)
                .collect();
            rows.sort_by_key(|values| format!("{values:?}"));
            (*table, rows)
        })
        .collect()
}

/// The inbound `corpus_erasures` row of `source_id` at `stamp`, under the source's own erasure key.
pub(crate) fn erasure_row(source_id: &str, stamp: HLC) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(erasure_uuid(source_id, stamp))),
        ("source_id".to_string(), TypedValue::Text(source_id.to_string())),
        ("physical_time".to_string(), TypedValue::Int(stamp.physical_time)),
        ("logical_count".to_string(), TypedValue::Int(i64::from(stamp.logical_count))),
        ("node_id".to_string(), TypedValue::Int(i64::from(stamp.node_id))),
    ])
}

pub(crate) const T_REINDEX: i64 = 3_000_000;

/// The distinct (model id, text) pairs the spies saw, as a set: the exact live inputs per model.
pub(crate) fn trace_pairs(trace: &Trace) -> BTreeSet<(String, String)> {
    trace.lock().expect("trace lock").iter().cloned().collect()
}

/// The expected set of (model id, text) pairs, built from literal pairs.
pub(crate) fn expected_pairs(pairs: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    pairs.iter().map(|(model, text)| (model.to_string(), text.to_string())).collect()
}

pub(crate) fn reset_trace(trace: &Trace) {
    trace.lock().expect("trace lock").clear();
}
