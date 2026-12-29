//! This folder's one setup file for the PalaceBridge lib tests: the in-memory estate, the
//! exportability chroma fixture and the recall helper, plus `NOW` and `fixture_palace_root`
//! re-exported from `tests/palace_reimport_support.rs`.

#[path = "../../tests/palace_reimport_support.rs"]
#[allow(dead_code)]
mod palace_reimport_support;
pub(super) use palace_reimport_support::{fixture_palace_root, NOW};

use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
};
use rusqlite::OpenFlags;

pub(super) fn open_estate() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coordinator
        .open(store, OwnerCredentials::new("palacebridge-rust-tests"), 0, 100)
        .expect("open estate");
    (Arc::new(Mutex::new(coordinator)), handle)
}

pub(super) fn make_exportability_chroma(dir: &std::path::Path, exportability_label: &str) {
    let palace_dir = dir.join("palace");
    std::fs::create_dir_all(&palace_dir).unwrap();
    let chroma_path = palace_dir.join("chroma.sqlite3");
    // Drop the file first so re-calls produce a fresh schema (SQLite doesn't
    // support DROP TABLE + re-INSERT idioms cleanly across reconnects here).
    let _ = std::fs::remove_file(&chroma_path);
    let conn = persistence_kit::sqlite_open_v2(&chroma_path, OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("open chroma fixture");
    conn.execute_batch(
        "CREATE TABLE collections (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            dimension INTEGER,
            database_id TEXT NOT NULL,
            config_json_str TEXT,
            schema_str TEXT
        );
        CREATE TABLE segments (
            id TEXT PRIMARY KEY,
            type TEXT NOT NULL,
            scope TEXT NOT NULL,
            collection TEXT NOT NULL
        );
        CREATE TABLE embeddings (
            id INTEGER PRIMARY KEY,
            segment_id TEXT NOT NULL,
            embedding_id TEXT NOT NULL,
            seq_id BLOB NOT NULL,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            UNIQUE (segment_id, embedding_id)
        );
        CREATE TABLE embedding_metadata (
            id INTEGER REFERENCES embeddings(id),
            key TEXT NOT NULL,
            string_value TEXT,
            int_value INTEGER,
            float_value REAL,
            bool_value INTEGER,
            PRIMARY KEY (id, key)
        );
        INSERT INTO collections (id, name, database_id)
        VALUES ('col-1', 'mempalace_drawers', 'db-1');
        INSERT INTO segments (id, type, scope, collection)
        VALUES ('seg-1', 'urn:chroma:segment/sqlite-metadata', 'METADATA', 'col-1');
        INSERT INTO embeddings (id, segment_id, embedding_id, seq_id)
        VALUES (1, 'seg-1', 'exportability-regression-doc-001', x'00');",
    )
    .unwrap();
    // The content is intentionally identical across imports; only exportability
    // varies so the test isolates the exportability-change detection path.
    conn.execute(
        "INSERT INTO embedding_metadata (id, key, string_value)
         VALUES (1, 'chroma:document', 'Stable content that never changes between imports.')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO embedding_metadata (id, key, string_value) VALUES (1, 'exportability', ?1)",
        [exportability_label],
    )
    .unwrap();
}

pub(super) fn current_drawers_all(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
) -> Vec<locus_kit::drawer::Drawer> {
    let frame = RecallFrame {
        filter_chain: vec![
            Filter::CurrentlyBelieve,
            Filter::Any(vec![
                Filter::UserConfirmed,
                Filter::Unconfirmed,
                Filter::AutomatedConfirmedOnly,
            ]),
            Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
            Filter::SensitivityAtMost(locus_kit::adjectives::AdjectiveSensitivity::Secret),
        ],
        hydration_level: HydrationLevel::Full,
        limit: Some(10_000_000),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    coord.lock().unwrap().recall(handle, frame, NOW).expect("recall")
}
