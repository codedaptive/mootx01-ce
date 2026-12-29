use corpus_kit::InvertedIndexStore;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, TypedValue};
use std::sync::Arc;

pub(crate) struct TempEstate {
    dir: std::path::PathBuf,
}

impl TempEstate {
    pub(crate) fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("iix-{tag}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        TempEstate { dir }
    }

    pub(crate) fn path(&self) -> String {
        self.dir.join("estate.sqlite").to_string_lossy().into_owned()
    }

    pub(crate) fn storage(&self) -> Arc<dyn Storage> {
        let config = EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: self.path(), busy_timeout_secs: 5.0 },
        );
        Arc::new(SqliteStorage::new(config).expect("open sqlite"))
    }
}

impl Drop for TempEstate {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}


pub(crate) fn open_sqlite_store() -> (Arc<InvertedIndexStore>, TempEstate) {
    let estate = TempEstate::new("store");
    let store = InvertedIndexStore::open_for_storage(&estate.storage()).expect("open InvertedIndexStore");
    (store, estate)
}

pub(crate) fn replace_backends() -> Vec<(&'static str, Arc<dyn Storage>, Option<TempEstate>)> {
    let in_memory: Arc<dyn Storage> = Arc::new(persistence_kit::inmemory::InMemoryStorage::new(
        EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory),
    ));
    let estate = TempEstate::new("replace");
    let sqlite = estate.storage();
    vec![("InMemory", in_memory, None), ("SQLite", sqlite, Some(estate))]
}

pub(crate) fn termfreq_rows(storage: &Arc<dyn Storage>) -> Vec<(String, String, i64)> {
    let rows = storage
        .row_store()
        .query_projected("iix_termfreqs", &["term", "item_id", "freq"], None, &[], None, None)
        .expect("read iix_termfreqs");
    let mut out: Vec<(String, String, i64)> = rows
        .iter()
        .map(|row| match (row.get("term"), row.get("item_id"), row.get("freq")) {
            (Some(TypedValue::Text(t)), Some(TypedValue::Text(i)), Some(TypedValue::Int(f))) => {
                (t.clone(), i.clone(), *f)
            }
            other => panic!("unexpected iix_termfreqs row shape: {other:?}"),
        })
        .collect();
    out.sort();
    out
}

pub(crate) fn doclen_rows(storage: &Arc<dyn Storage>) -> Vec<(String, i64)> {
    let rows = storage
        .row_store()
        .query_projected("iix_doclens", &["item_id", "length"], None, &[], None, None)
        .expect("read iix_doclens");
    let mut out: Vec<(String, i64)> = rows
        .iter()
        .map(|row| match (row.get("item_id"), row.get("length")) {
            (Some(TypedValue::Text(i)), Some(TypedValue::Int(l))) => (i.clone(), *l),
            other => panic!("unexpected iix_doclens row shape: {other:?}"),
        })
        .collect();
    out.sort();
    out
}

pub(crate) fn tf_rows(rows: &[(&str, &str, i64)]) -> Vec<(String, String, i64)> {
    let mut out: Vec<_> = rows.iter().map(|(t, i, f)| (t.to_string(), i.to_string(), *f)).collect();
    out.sort();
    out
}

pub(crate) fn dl_rows(rows: &[(&str, i64)]) -> Vec<(String, i64)> {
    let mut out: Vec<_> = rows.iter().map(|(i, l)| (i.to_string(), *l)).collect();
    out.sort();
    out
}

pub(crate) const DOC1_V1: &[&str] = &["alpha", "alpha", "beta", "gamma"];

pub(crate) const DOC1_V2: &[&str] = &["alpha", "beta", "beta", "beta", "delta"];

pub(crate) const DOC2: &[&str] = &["gamma", "beta"];

pub(crate) fn expected_v1_termfreqs() -> Vec<(String, String, i64)> {
    tf_rows(&[
        ("alpha", "doc-1", 2),
        ("beta", "doc-1", 1),
        ("beta", "doc-2", 1),
        ("gamma", "doc-1", 1),
        ("gamma", "doc-2", 1),
    ])
}

pub(crate) fn expected_v2_termfreqs() -> Vec<(String, String, i64)> {
    tf_rows(&[
        ("alpha", "doc-1", 1),
        ("beta", "doc-1", 3),
        ("beta", "doc-2", 1),
        ("delta", "doc-1", 1),
        ("gamma", "doc-2", 1),
    ])
}
