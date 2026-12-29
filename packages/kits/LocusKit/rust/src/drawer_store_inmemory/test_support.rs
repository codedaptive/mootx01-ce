//! Fixtures shared by the identity-inheritance and source-mutation-session tests: the stored fact rows and bindings, the candidate fact fixture, and the recording source-mutation observer with its seeded store.
use super::*;
use crate::source_mutation::{SourceMutationObserver, SourceMutationSession};
use persistence_kit::{RowStore, StorageRow};

pub(super) const FILED: i64 = 1_600_000_000_000;

pub(super) fn stored(id: &str, state: i64, schema: &str, digest: &str, start: i64, end: i64) -> StorageRow {
    let text = |value: &str| TypedValue::Text(value.into());
    StorageRow { values: BTreeMap::from([
        ("id".into(), text(id)), ("subject".into(), text("Jack")), ("predicate".into(), text("birthday")),
        ("object".into(), text("June 20th")), ("sourceDrawerID".into(), text("source")),
        ("addedBy".into(), text("first-pass")), ("evidenceQuote".into(), text("quote")),
        ("evidenceStart".into(), TypedValue::Int(start)), ("evidenceEnd".into(), TypedValue::Int(end)),
        ("evidenceStartUTF8Byte".into(), TypedValue::Int(start)), ("evidenceEndUTF8Byte".into(), TypedValue::Int(end)),
        ("sourceDigest".into(), text(digest)), ("extractorModelID".into(), text("first")),
        ("extractionSchemaVersion".into(), text(schema)), ("adjectiveBitmap".into(), TypedValue::Bitmap(state)),
        ("operationalBitmap".into(), TypedValue::Bitmap(0)), ("template_bitmap".into(), TypedValue::Bitmap(0)),
        ("filedAt".into(), TypedValue::Timestamp(FILED)), ("derivation_result_id".into(), text("result-1")),
    ]) }
}

pub(super) fn active(id: &str) -> StorageRow { stored(id, 0, "v1", "digest", 0, 10) }

pub(super) fn bound(ids: &[&str]) -> std::collections::HashSet<String> { ids.iter().map(|id| id.to_string()).collect() }

pub(super) const CANDIDATE_NOW: i64 = 1_700_000_000_000;

pub(super) fn candidate(id: &str, start: i64, end: i64) -> KGFact {
    let mut fact = KGFact::new(id.into(), "Jack".into(), "birthday".into(), "June 20th".into(), "source".into(), CANDIDATE_NOW);
    fact.added_by = "distilled-fact-duty".into();
    fact.evidence_quote = "quote".into();
    fact.evidence_start = start; fact.evidence_end = end;
    fact.evidence_start_utf8_byte = start; fact.evidence_end_utf8_byte = end;
    fact.source_digest = "digest".into();
    fact.extractor_model_id = "second".into(); fact.extraction_schema_version = "v2".into();
    fact
}

const NOW: i64 = 1_700_000_000;

#[derive(Default)]
pub(super) struct Log { pub(super) events: Mutex<Vec<String>>, pub(super) fail_on_observe: bool }

struct Recorder(Arc<Log>);

struct Session(Arc<Log>);

impl SourceMutationObserver for Recorder {
    fn session(&self) -> Arc<dyn SourceMutationSession> {
        self.0.events.lock().unwrap().push("session".into());
        Arc::new(Session(self.0.clone()))
    }
}

impl SourceMutationSession for Session {
    fn observe(&self, before: Option<&StorageRow>, after: Option<&StorageRow>, _rows: &Arc<dyn RowStore>, _now: i64) -> persistence_kit::error::StorageResult<()> {
        if self.0.fail_on_observe {
            return Err(persistence_kit::StorageError::BackendError { underlying: "injected".into() });
        }
        let id = |row: Option<&StorageRow>| match row.and_then(|r| r.get("id")) { Some(TypedValue::Text(s)) => s.clone(), _ => "-".into() };
        self.0.events.lock().unwrap().push(format!("observe {} {}", id(before), id(after)));
        Ok(())
    }
    fn finish(&self, rows: &Arc<dyn RowStore>, _now: i64) -> persistence_kit::error::StorageResult<()> {
        // The transaction's own rows: the body's writes are visible here.
        let edited = rows.count("drawers", Some(&StoragePredicate::Eq(Column::new("drawers", "content"), TypedValue::Text("edited".into()))))?;
        self.0.events.lock().unwrap().push(format!("finish {edited}"));
        Ok(())
    }
}

pub(super) fn seeded(log: Arc<Log>) -> (InMemoryDrawerStore, Vec<String>) {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let ids: Vec<String> = (0..3).map(|i| {
        let id = Uuid::new_v4().to_string();
        let mut drawer = Drawer::new(&id, &format!("note {i}"), &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
        drawer.udc_code = "001".into();
        store.add_drawer(&drawer, NOW).unwrap();
        id
    }).collect();
    assert!(store.set_source_mutation_observer(Some(Arc::new(Recorder(log)))));
    (store, ids)
}
