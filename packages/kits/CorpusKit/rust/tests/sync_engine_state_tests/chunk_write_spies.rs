// Routes, spellings and assertions for the guarded chunk write cases.
// Past 150 lines: the fixtures the guarded chunk write cases share; one setup file keeps them in one place.
use super::*;

/// The base of the keys this gate writes: `fresh_key(n)` is this literal plus `n`. Each key is
/// admitted by at most one write, so a key a refusal names stays absent.
pub(crate) const FRESH_BASE: u128 = 0xcafe_babe_0000_4000_8000_0000_0000_0000;
pub(crate) const ROUTES: [Route; 2] = [Route::Direct, Route::CallerTransaction];
pub(crate) const OPS: [Op; 2] = [Op::Insert, Op::Upsert];

/// How a sync write reaches the seam: a direct call, or inside the caller's own transaction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Route {
    Direct,
    CallerTransaction,
}

/// The sync operation of a chunk write.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    Insert,
    Upsert,
}

/// The chunk ingested for S before any lifecycle change: its key and its full row.
pub(crate) struct Seeded {
    pub(crate) key: Uuid,
    pub(crate) row: BTreeMap<String, TypedValue>,
}

/// A storage whose writes pass through `log`, and the seam a sync write takes over it.
pub(crate) struct Spied {
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) log: Arc<WriteLog>,
}

impl Spied {
    pub(crate) fn over(estate: &Estate) -> Self {
        let log = Arc::new(WriteLog::default());
        Spied { storage: faulting(&estate.storage, &log), log }
    }

    /// The seam over this storage. A public enable binds the same `Arc`, so the seam finds that binding.
    pub(crate) fn seam(&self) -> CorpusInboundSyncStorage {
        CorpusInboundSyncStorage::new(Arc::clone(&self.storage))
    }

    /// One sync write through the seam, returning its outcome. The attempt count and the full chunk
    /// rows must not change, so a refused or no-op write leaves no trace.
    pub(crate) fn write_without_trace(&self, label: &str, route: Route, op: Op, row: &BTreeMap<String, TypedValue>) -> StorageResult<()> {
        let attempts = self.log.attempts_on(CHUNK_TABLE);
        let before = chunk_rows(&self.storage);
        let outcome = chunk_sync_write(&self.seam(), route, op, row);
        assert_eq!(self.log.attempts_on(CHUNK_TABLE), attempts, "{label}: {route:?} {op:?} reaches no chunk write attempt");
        assert_eq!(chunk_rows(&self.storage), before, "{label}: {route:?} {op:?} leaves the full chunk rows unchanged");
        outcome
    }
}

/// Every `chunks` row of `storage`, read on the raw storage and sorted by key: the full canonical rows.
pub(crate) fn chunk_rows(storage: &Arc<dyn Storage>) -> Vec<BTreeMap<String, TypedValue>> {
    let mut rows: Vec<BTreeMap<String, TypedValue>> = storage
        .row_store()
        .query(CHUNK_TABLE, None, &[], None, None)
        .expect("read the chunk rows")
        .into_iter()
        .map(|row| row.values)
        .collect();
    rows.sort_by_key(|values| match values.get("id") {
        Some(TypedValue::Uuid(id)) => *id,
        _ => Uuid::nil(),
    });
    rows
}

/// One sync write of `row` to `chunks` through `seam`, directly or inside the caller's own
/// transaction. The upsert conflicts on `id`, as the engines send it.
pub(crate) fn chunk_sync_write(seam: &CorpusInboundSyncStorage, route: Route, op: Op, row: &BTreeMap<String, TypedValue>) -> StorageResult<()> {
    let write = |rows: &dyn RowStore| match op {
        Op::Insert => rows.insert_sync(CHUNK_TABLE, row.clone()).map(|_| ()),
        Op::Upsert => rows.upsert_sync(CHUNK_TABLE, row.clone(), &["id".to_string()]).map(|_| ()),
    };
    match route {
        Route::Direct => write(seam.row_store().as_ref()),
        Route::CallerTransaction => {
            seam.transaction(IsolationLevel::Serializable, &mut |txn| write(txn.row_store().as_ref()))
        }
    }
}

/// The spellings of `key` the seam must classify: typed, lower-case text, and mixed-case text.
pub(crate) fn spellings(key: Uuid) -> Vec<(&'static str, TypedValue)> {
    let lower = key.to_string();
    let mixed = mixed_case(&lower);
    assert!(
        mixed.bytes().any(|b| b.is_ascii_uppercase()) && mixed.bytes().any(|b| b.is_ascii_lowercase()),
        "the mixed spelling of {key} carries both cases"
    );
    vec![("typed", TypedValue::Uuid(key)), ("lower", TypedValue::Text(lower)), ("mixed", TypedValue::Text(mixed))]
}

/// `text` with its ASCII letters alternately upper- and lower-case.
pub(crate) fn mixed_case(text: &str) -> String {
    let mut upper = true;
    text.chars()
        .map(|c| {
            if !c.is_ascii_alphabetic() {
                return c;
            }
            upper = !upper;
            if upper { c.to_ascii_uppercase() } else { c }
        })
        .collect()
}

/// Malformed id spellings of `key`, and a missing id. The seam refuses each before it reads the lifecycle.
pub(crate) fn malformed_ids(key: Uuid) -> Vec<(&'static str, Option<TypedValue>)> {
    vec![
        ("simple", Some(TypedValue::Text(key.simple().to_string()))),
        ("braced", Some(TypedValue::Text(key.braced().to_string()))),
        ("urn", Some(TypedValue::Text(key.urn().to_string()))),
        ("missing", None),
    ]
}

/// `template` as a chunk of `SOURCE_U`, which no erasure covers, under `id`, or without an `id` when `id` is `None`.
pub(crate) fn candidate_row(template: &BTreeMap<String, TypedValue>, id: Option<TypedValue>) -> BTreeMap<String, TypedValue> {
    let mut row = template.clone();
    row.insert("source_id".to_string(), TypedValue::Text(SOURCE_U.to_string()));
    match id {
        Some(id) => {
            row.insert("id".to_string(), id);
        }
        None => {
            row.remove("id");
        }
    }
    row
}

/// A key that no write in this gate admits before its own case.
pub(crate) fn fresh_key(n: u128) -> Uuid {
    Uuid::from_u128(FRESH_BASE + n)
}

/// Ingest S on `storage` through the composition and return its one chunk. Ingest does not pass the seam.
pub(crate) fn seed_held_chunk(storage: &Arc<dyn Storage>) -> Seeded {
    Corpus::open(Arc::clone(storage), EmbeddingModelConfig::Deterministic)
        .expect("open corpus")
        .ingest(TEXT_S, SOURCE_S, T_INGEST)
        .expect("ingest S");
    let keys = chunk_ids(storage, SOURCE_S);
    let mut rows = chunk_rows(storage);
    assert!(keys.len() == 1 && rows.len() == 1, "precondition: the estate holds only the one chunk of S");
    Seeded { key: keys[0], row: rows.remove(0) }
}

pub(crate) fn corrupt_lifecycle_row(storage: &Arc<dyn Storage>) {
    CorpusSyncEngineStateStore::open_for_storage(storage)
        .expect("declare the lifecycle table");
    storage
        .row_store()
        .upsert(
            STATE_TABLE,
            BTreeMap::from([
                ("engine_kind".to_string(), TypedValue::Text("federation".to_string())),
                ("initialization_state".to_string(), TypedValue::Text("bogus".to_string())),
            ]),
            &["engine_kind".to_string()],
        )
        .expect("store an unreadable initialization state");
}

/// Under a resolved lifecycle, a new row in each spelling, by each route and operation, is stored
/// once under its typed key. A held key's `{id}`-only duplicate, in each spelling, and a peer's
/// rewrite of its text leave no trace.
pub(crate) fn assert_admitted(label: &str, spied: &Spied, seeded: &Seeded, base: u128) {
    let mut next = base;
    for route in ROUTES {
        for op in OPS {
            for index in 0..3 {
                let key = fresh_key(next);
                next += 1;
                let (name, id) = spellings(key).swap_remove(index);
                let row = candidate_row(&seeded.row, Some(id));
                let attempts = spied.log.attempts_on(CHUNK_TABLE);
                let outcome = chunk_sync_write(&spied.seam(), route, op, &row);
                assert!(outcome.is_ok(), "{label}: a new {name} row by {route:?} {op:?} is admitted: {outcome:?}");
                assert_eq!(
                    spied.log.attempts_on(CHUNK_TABLE),
                    attempts + 1,
                    "{label}: a new {name} row by {route:?} {op:?} reaches storage once"
                );
                assert!(
                    chunk_rows(&spied.storage).iter().any(|values| values.get("id") == Some(&TypedValue::Uuid(key))),
                    "{label}: a new {name} row by {route:?} {op:?} is stored under its typed key"
                );
            }
        }
    }
    for (name, id) in spellings(seeded.key) {
        for route in ROUTES {
            for op in OPS {
                let duplicate = BTreeMap::from([("id".to_string(), id.clone())]);
                let outcome = spied.write_without_trace(label, route, op, &duplicate);
                assert!(outcome.is_ok(), "{label}: a held {name} {{id}}-only duplicate by {route:?} {op:?} is a no-op: {outcome:?}");
            }
        }
    }
    let mut rewrite = seeded.row.clone();
    rewrite.insert("text".to_string(), TypedValue::Text("rewritten by a peer".to_string()));
    let outcome = spied.write_without_trace(label, Route::Direct, Op::Upsert, &rewrite);
    assert!(outcome.is_ok(), "{label}: a held chunk is not rewritten by a peer: {outcome:?}");
}

/// The storage error a refused sync chunk write returns.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Refusal {
    /// A storage fault below the lifecycle read, such as an injected read fault.
    BackendError,
    /// The lifecycle refusal: an unresolved intent, an unreadable lifecycle row, or an initialized
    /// record no public enable has bound on this storage instance.
    BackendUnavailable,
}

impl Refusal {
    pub(crate) fn matches(self, outcome: &StorageResult<()>) -> bool {
        match self {
            Refusal::BackendError => matches!(outcome, Err(StorageError::BackendError { .. })),
            Refusal::BackendUnavailable => matches!(outcome, Err(StorageError::BackendUnavailable { .. })),
        }
    }
}

/// Under an unresolved lifecycle, a new row in each spelling and a held `{id}`-only duplicate are
/// refused with `expected`, by each route and operation, and each refusal writes nothing.
pub(crate) fn assert_refused(label: &str, spied: &Spied, seeded: &Seeded, expected: Refusal) {
    let mut cases = Vec::new();
    for (name, id) in spellings(fresh_key(0)) {
        cases.push((format!("new {name} row"), candidate_row(&seeded.row, Some(id))));
    }
    for (name, id) in spellings(seeded.key) {
        cases.push((format!("held {name} {{id}}-only duplicate"), BTreeMap::from([("id".to_string(), id)])));
    }
    for (case, row) in &cases {
        for route in ROUTES {
            for op in OPS {
                let outcome = spied.write_without_trace(label, route, op, row);
                assert!(
                    expected.matches(&outcome),
                    "{label}: {case} by {route:?} {op:?} is refused as {expected:?}: {outcome:?}"
                );
            }
        }
    }
}

/// A malformed or missing id is a constraint violation by each route and operation, whatever the
/// lifecycle, and each refusal writes nothing.
pub(crate) fn assert_malformed_refused(label: &str, spied: &Spied, seeded: &Seeded) {
    for (name, id) in malformed_ids(fresh_key(0)) {
        let row = candidate_row(&seeded.row, id);
        for route in ROUTES {
            for op in OPS {
                let outcome = spied.write_without_trace(label, route, op, &row);
                assert!(
                    matches!(outcome, Err(StorageError::ConstraintViolation { .. })),
                    "{label}: a {name} id by {route:?} {op:?} is a constraint violation: {outcome:?}"
                );
            }
        }
    }
}

/// A caller transaction that writes an admitted row and then fails is rolled back: the write was
/// admitted and attempted once, and no row remains.
pub(crate) fn assert_caller_abort_leaves_no_row(spied: &Spied, seeded: &Seeded, key: Uuid) {
    let row = candidate_row(&seeded.row, Some(TypedValue::Uuid(key)));
    let attempts = spied.log.attempts_on(CHUNK_TABLE);
    let before = chunk_rows(&spied.storage);
    let outcome = spied.seam().transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().insert_sync(CHUNK_TABLE, row.clone())?;
        Err(StorageError::BackendError { underlying: "the caller aborts after the admitted write".to_string() })
    });
    assert!(outcome.is_err(), "the caller's abort is returned to the caller");
    assert_eq!(spied.log.attempts_on(CHUNK_TABLE), attempts + 1, "the admitted write reached storage once before the abort");
    assert_eq!(chunk_rows(&spied.storage), before, "the abort rolls the admitted row back");
}
