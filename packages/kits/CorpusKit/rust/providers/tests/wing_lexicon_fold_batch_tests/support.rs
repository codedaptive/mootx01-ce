//! Shared stores, vector readers and snapshots for the wing lexicon fold tests, the timestamp probe and the reference fold.
//! This is the folder's one support file, over 150 lines because it holds every helper the folder's tests share.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit::tokenizer::default_keyword_tokens;
use corpus_kit_providers::wing_lexicon_store::{WingLexiconChange, WingLexiconDocument, WingLexiconError, WingLexiconStore};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, IsolationLevel, SqliteStorage, Storage,
    StorageError, StorageTransaction, TypedValue};
use uuid::Uuid;

pub(super) fn memory() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)))
}

/// A scratch SQLite store whose files are removed when the guard drops.
pub(super) struct Scratch(pub(super) std::path::PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display())); }
    }
}

pub(super) fn sqlite() -> (Arc<dyn Storage>, Scratch) {
    let path = std::env::temp_dir().join(format!("wing-fold-batch-{}.sqlite", Uuid::new_v4()));
    (Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 })).unwrap()), Scratch(path))
}

pub(super) fn prepared(storage: Arc<dyn Storage>) -> (Arc<dyn Storage>, WingLexiconStore) {
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();
    storage.migrate(&WingLexiconStore::payload_schema_declaration()).unwrap();
    let store = WingLexiconStore::new(storage.clone());
    (storage, store)
}

pub(super) fn vector() -> serde_json::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap()
        .join("Tests/Conformance/wing_lexicon_fold_v1.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn document(value: &serde_json::Value) -> Option<WingLexiconDocument> {
    if value.is_null() { return None; }
    let text = match value.get("text") {
        Some(text) => text.as_str().unwrap().to_string(),
        None => value["repeat"]["unit"].as_str().unwrap().repeat(value["repeat"]["count"].as_u64().unwrap() as usize),
    };
    Some(WingLexiconDocument { id: value["id"].as_str().unwrap().into(), revision: value["revision"].as_i64().unwrap(),
        digest: value["digest"].as_str().unwrap().into(), text, raw_state: value["rawState"].as_i64().unwrap(),
        raw_sensitivity: value["rawSensitivity"].as_i64().unwrap() })
}

pub(super) fn changes(wing: &serde_json::Value) -> Vec<WingLexiconChange> {
    wing["changes"].as_array().unwrap().iter().map(|c| WingLexiconChange {
        source_id: c["sourceID"].as_str().unwrap().into(),
        previous: document(&c["previous"]), current: document(&c["current"]),
    }).collect()
}

pub(super) fn in_transaction(storage: &Arc<dyn Storage>, body: &mut dyn FnMut(&dyn StorageTransaction) -> Result<(), StorageError>) {
    storage.transaction(IsolationLevel::Serializable, body).unwrap();
}

pub(super) fn fail(error: impl std::fmt::Display) -> StorageError { StorageError::BackendError { underlying: error.to_string() } }

/// The counts row (blob bytes, doc count, vocab size) and every reference as
/// (content id, revision, digest, updated_at), sorted.
pub(super) fn snapshot(storage: &Arc<dyn Storage>) -> (Vec<(Vec<u8>, i64, i64)>, Vec<(String, i64, String, String)>) {
    let rows = storage.row_store();
    let mut counts: Vec<_> = rows.query("corpus_provider_counts", None, &[], None, None).unwrap().iter().map(|row| {
        let Some(TypedValue::Blob(bytes)) = row.get("counts") else { panic!("counts blob") };
        let int = |key: &str| match row.get(key) { Some(TypedValue::Int(n)) => *n, _ => panic!("{key}") };
        (bytes.clone(), int("doc_count"), int("vocab_size"))
    }).collect();
    counts.sort();
    let mut references: Vec<_> = rows.query("corpus_provider_count_references", None, &[], None, None).unwrap().iter().map(|row| {
        let text = |key: &str| match row.get(key) { Some(TypedValue::Text(s)) => s.clone(), _ => panic!("{key}") };
        let Some(TypedValue::Int(revision)) = row.get("revision") else { panic!("revision") };
        (text("content_id"), *revision, text("digest"), format!("{:?}", row.get("updated_at")))
    }).collect();
    references.sort();
    (counts, references)
}

#[derive(Clone, Copy, Debug)]
pub(super) enum TimestampWrite { FoldBatch, FoldMutations, MarkDirty, Rebuild }

pub(super) const TIMESTAMP_WRITES: [TimestampWrite; 4] = [TimestampWrite::FoldBatch,
    TimestampWrite::FoldMutations, TimestampWrite::MarkDirty, TimestampWrite::Rebuild];
const TIMESTAMP_WING: &str = "2f17c1ab-86b5-48a1-9d46-80e077660701";
const LEXICON_VERSION: &str = "wing-lexicon-current-v1";

pub(super) fn write_timestamp(operation: TimestampWrite, storage: &Arc<dyn Storage>, store: &WingLexiconStore,
                   now_secs: i64) -> Result<(), WingLexiconError> {
    let docs: Vec<_> = (0..3).map(|i| WingLexiconDocument {
        id: format!("timestamp-{i}"), revision: 1, digest: format!("timestamp-digest-{i}"),
        text: "harbour ferry tide".into(), raw_state: 0, raw_sensitivity: 0,
    }).collect();
    match operation {
        TimestampWrite::FoldBatch => store.fold_batch(TIMESTAMP_WING, "timestamp-members", &docs,
            now_secs, docs.len()).map(|_| ()),
        TimestampWrite::FoldMutations => {
            let changes: Vec<_> = docs.into_iter().map(|doc| WingLexiconChange {
                source_id: doc.id.clone(), previous: None, current: Some(doc),
            }).collect();
            // Use the supplied rows without a surrounding rollback so this
            // probe also detects writes made before an invalid instant is refused.
            store.fold_mutations(TIMESTAMP_WING, &changes, now_secs, &storage.row_store())
        },
        TimestampWrite::MarkDirty => store.mark_dirty(TIMESTAMP_WING, "timestampProbe", now_secs),
        TimestampWrite::Rebuild => store.rebuild(TIMESTAMP_WING, "timestamp-members", &docs,
            now_secs, docs.len(), || Ok(true)).map(|_| ()),
    }
}

pub(super) fn assert_timestamp_rows(now_secs: i64, expected_millis: i64) {
    for operation in TIMESTAMP_WRITES {
        let (storage, files) = sqlite();
        let (storage, store) = prepared(storage);
        write_timestamp(operation, &storage, &store, now_secs).unwrap();
        let model = WingLexiconStore::model_id(TIMESTAMP_WING).unwrap();
        let counts = CorpusProviderCountsStore::new(storage.clone());
        assert_eq!(counts.load(&model, LEXICON_VERSION).unwrap().unwrap().updated_at_millis,
            expected_millis, "{operation:?} typed counts instant");
        let references = counts.references(&model, LEXICON_VERSION).unwrap();
        let expected_references = if matches!(operation, TimestampWrite::MarkDirty) { 0 } else { 3 };
        assert_eq!(references.len(), expected_references, "{operation:?} typed references");
        for reference in &references {
            assert_eq!(reference.updated_at_millis, expected_millis,
                "{operation:?} typed reference {}", reference.content_id);
        }

        // Read the estate file itself: typed round trips alone can conceal a
        // symmetric seconds/milliseconds mistake in the persistence layer.
        let connection = persistence_kit::sqlite_open_v2(files.0.to_str().unwrap(), Default::default())
            .expect("SQLite initialisation").expect("open estate file");
        let mut statement = connection.prepare(
            "SELECT updated_at, typeof(updated_at) FROM corpus_provider_counts \
             WHERE model_id = ?1 AND model_version = ?2 \
             UNION ALL \
             SELECT updated_at, typeof(updated_at) FROM corpus_provider_count_references \
             WHERE model_id = ?1 AND model_version = ?2"
        ).unwrap();
        let raw: Vec<(String, String)> = statement.query_map([model.as_str(), LEXICON_VERSION],
            |row| Ok((row.get(0)?, row.get(1)?))).unwrap().collect::<Result<_, _>>().unwrap();
        assert_eq!(raw.len(), expected_references + 1, "{operation:?} raw rows");
        for (text, storage_type) in raw {
            assert_eq!(storage_type, "text", "{operation:?} updated_at is ISO8601 TEXT");
            assert_eq!(persistence_kit::timestamp::parse_iso8601(&text), Some(expected_millis),
                "{operation:?} raw updated_at {text:?}");
        }
    }
}

pub(super) const BULK_WING: &str = "5d4c3b2a-1f0e-4d9c-8b7a-6f5e4d3c2b1a";

/// 501 inserts cross WingLexiconStore's REFERENCE_CHUNK = 500 by one id.
pub(super) fn bulk() -> Vec<WingLexiconChange> {
    (0..501).map(|i| {
        let doc = WingLexiconDocument { id: format!("bulk-{i:04}"), revision: 1, digest: format!("bulk-digest-{i}"),
            text: format!("bulk anchor term{} shared words {}", i % 37, i % 11), raw_state: 0, raw_sensitivity: 0 };
        WingLexiconChange { source_id: doc.id.clone(), previous: None, current: Some(doc) }
    }).collect()
}

/// The one-at-a-time fold, kept here as the reference: the
/// single-change rules applied to an in-memory model of one wing (pairs, count,
/// reason, membership revision, references), one change at a time.
#[derive(Default)]
pub(super) struct ReferenceFold {
    pub(super) pairs: BTreeMap<String, BTreeMap<String, u64>>,
    pub(super) count: usize,
    pub(super) reason: Option<String>,
    pub(super) membership_revision: String,
    pub(super) written: bool,
    pub(super) refs: BTreeMap<String, (i64, String)>,
}
impl ReferenceFold {
    fn admitted(d: &WingLexiconDocument) -> bool {
        !d.id.is_empty() && !d.digest.is_empty() && (d.raw_state & 0x3f) <= 3
            && (d.raw_sensitivity == 0 || d.raw_sensitivity == 16)
    }
    /// Directed pairs within four tokens either side; None is a work limit
    /// (a document costing more than 1,000,000 events).
    fn pairs_of(d: &WingLexiconDocument) -> Option<BTreeMap<String, BTreeMap<String, u64>>> {
        let terms = default_keyword_tokens(&d.text); let n = terms.len();
        if (if n < 5 { n * n.saturating_sub(1) } else { n * 8 - 20 }) > 1_000_000 { return None; }
        let mut out: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
        for center in 0..n {
            for context in center.saturating_sub(4)..n.min(center + 5) {
                if context != center { *out.entry(terms[center].clone()).or_default().entry(terms[context].clone()).or_default() += 1; }
            }
        }
        Some(out)
    }
    pub(super) fn apply(&mut self, change: &WingLexiconChange) {
        let reference = self.refs.get(&change.source_id).cloned();
        let next = change.current.as_ref().filter(|d| Self::admitted(d));
        if let (Some((rev, digest)), Some(next)) = (&reference, next) { if *rev == next.revision && *digest == next.digest { return; } }
        self.written = true;
        let (original_pairs, original_count) = (self.pairs.clone(), self.count);
        let mut work_limited = self.reason.as_deref() == Some("workLimit");
        let mut can_fold = !matches!(self.reason.as_deref(), Some("revisedSource" | "workLimit"));
        if can_fold { if let Some((rev, digest)) = &reference {
            match change.previous.as_ref().filter(|p| p.revision == *rev && p.digest == *digest) {
                Some(previous) => match Self::pairs_of(previous) {
                    Some(old) => for (term, contexts) in old {
                        for (context, value) in contexts {
                            match self.pairs.get_mut(&term).and_then(|m| m.get_mut(&context)) {
                                Some(existing) if *existing >= value => *existing -= value,
                                _ => can_fold = false,
                            }
                        }
                        if let Some(m) = self.pairs.get_mut(&term) { m.retain(|_, n| *n > 0); if m.is_empty() { self.pairs.remove(&term); } }
                    },
                    None => { can_fold = false; work_limited = true; }
                },
                None => can_fold = false,
            }
            self.count = self.count.saturating_sub(1);
        } }
        if let Some(next) = next.filter(|_| can_fold) {
            match Self::pairs_of(next) {
                Some(new) => { for (term, contexts) in new { for (context, value) in contexts {
                    *self.pairs.entry(term.clone()).or_default().entry(context).or_default() += value; } } self.count += 1; }
                None => { can_fold = false; work_limited = true; }
            }
        }
        if !can_fold { self.pairs = original_pairs; self.count = original_count; }
        self.reason = Some(if work_limited { "workLimit" } else if can_fold { "sourceMutation" } else { "revisedSource" }.into());
        self.membership_revision = format!("pending:{}", change.source_id);
        self.refs.remove(&change.source_id);
        if let Some(next) = next.filter(|_| can_fold) { self.refs.insert(next.id.clone(), (next.revision, next.digest.clone())); }
    }
}
