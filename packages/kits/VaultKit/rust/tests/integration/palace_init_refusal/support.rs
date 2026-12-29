//! The palace fixtures, the estate, the two imports, the refusing seam and the refusal assertion
//! the SQLite initialisation refusal tests share. Past 150 lines: the two SQL schemas and the
//! helpers are one fixture set that every test file in this folder reads.

use std::error::Error as _;
use std::path::Path;
use std::sync::{Arc, Mutex};

use estate_encryption::{with_sqlite_initialize_override, SqliteInitializeOverride};
use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle, EncodeSpeed};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};
use persistence_kit::StorageError;
use rusqlite::params;
use vault_kit::palace_bridge::PalaceBridge;
use vault_kit::{
    DrawerMapping, ImportReport, MemPalaceChromaAdapter, ObsidianAdapter, VaultBridge,
    VaultKitError,
};

/// Fixed operation instant (epoch milliseconds), so every receipt and drawer stamp is deterministic.
pub(super) const NOW: i64 = 1_765_000_000_000;

/// The rc the seam reports in place of the recorded initialisation result. Any non-`SQLITE_OK`
/// value takes the same refusal path. 21 is the value PersistenceKit's routing test pins, so the
/// expected text below names this rc.
pub(super) const RC: i32 = 21;

/// The Display text of `SqliteInitializeFailed { rc: 21 }`, pinned byte for byte. It is the text
/// PersistenceKit's `sqlite_open_routing_tests.rs` pins.
pub(super) const REFUSAL_RC21: &str = concat!(
    "SQLite failed to initialise in this process (rc=21); every open routed through ",
    "sqliteOpenV2 is refused until the process restarts, and nothing was opened",
);

/// Embedding id of the one chroma row in the chroma-only fixture.
pub(super) const ALPHA: &str = "palace-doc-alpha";

/// The shared MemPalace fixture palace, read as a foreign format. It holds all three stores.
pub(super) const FIXTURE_PALACE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../Tests/VaultKitTests/Fixtures/mempalace"
);

/// The chroma tables MemPalace writes, with one collection and its metadata segment. The layout
/// matches `palace_refused_batch/support.rs`, which the palace import reads.
pub(super) const CHROMA_SCHEMA: &str = "
    CREATE TABLE collections (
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
    VALUES ('seg-1', 'urn:chroma:segment/sqlite-metadata', 'METADATA', 'col-1');";

/// The knowledge-graph tables the import reads. `triples` stays empty, but the import prepares a
/// statement against it, so it must exist.
pub(super) const KG_SCHEMA: &str = "
    CREATE TABLE triples (
        id TEXT PRIMARY KEY,
        subject TEXT NOT NULL DEFAULT '',
        predicate TEXT NOT NULL DEFAULT '',
        object TEXT NOT NULL DEFAULT '',
        valid_from TEXT,
        valid_to TEXT,
        confidence REAL,
        source_drawer_id TEXT NOT NULL DEFAULT ''
    );
    CREATE TABLE entities (
        id TEXT PRIMARY KEY,
        name TEXT,
        type TEXT,
        properties TEXT,
        created_at TEXT
    );";

/// Write `<root>/palace/chroma.sqlite3` with one drawer and no other store. The file is written
/// through PersistenceKit's open before any seam is installed, so the gate under test passes it.
pub(super) fn write_chroma_only_palace(root: &Path) {
    let palace_dir = root.join("palace");
    std::fs::create_dir_all(&palace_dir).expect("create palace dir");
    let conn = persistence_kit::sqlite_open_v2(
        palace_dir.join("chroma.sqlite3"),
        rusqlite::OpenFlags::default(),
    )
    .expect("SQLite initialization must succeed")
    .expect("create chroma fixture");
    conn.execute_batch(CHROMA_SCHEMA).expect("chroma schema");
    conn.execute(
        "INSERT INTO embeddings (id, segment_id, embedding_id, seq_id) \
         VALUES (1, 'seg-1', ?1, x'00')",
        params![ALPHA],
    )
    .expect("embedding row");
    conn.execute(
        "INSERT INTO embedding_metadata (id, key, string_value) \
         VALUES (1, 'chroma:document', ?1)",
        params!["Alpha drawer body, stated once."],
    )
    .expect("document metadata row");
    conn.execute(
        "INSERT INTO embedding_metadata (id, key, string_value) \
         VALUES (1, 'exportability', 'public')",
        [],
    )
    .expect("exportability metadata row");
}

/// Write `<root>/knowledge_graph.sqlite3` with one entity and no other store. Written through
/// PersistenceKit's open before any seam is installed, so the gate under test passes it.
pub(super) fn write_kg_only_palace(root: &Path) {
    std::fs::create_dir_all(root).expect("create palace root");
    let conn = persistence_kit::sqlite_open_v2(
        root.join("knowledge_graph.sqlite3"),
        rusqlite::OpenFlags::default(),
    )
    .expect("SQLite initialization must succeed")
    .expect("create kg fixture");
    conn.execute_batch(KG_SCHEMA).expect("kg schema");
    conn.execute(
        "INSERT INTO entities (id, name, type, properties, created_at) \
         VALUES ('entity-alpha', 'alpha', 'concept', '{}', NULL)",
        [],
    )
    .expect("entity row");
}

/// A fresh estate on an in-memory store. It is opened before any seam is installed.
pub(super) fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("palace-init-refusal-tests"), 0, 100)
        .expect("open estate");
    (coord, handle)
}

pub(super) fn import_palace(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    root: &Path,
) -> Result<ImportReport, VaultKitError> {
    PalaceBridge::new(Arc::clone(coord)).import_palace(root, handle, NOW, None, EncodeSpeed::Foreground)
}

pub(super) fn import_mem_palace(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    root: &Path,
) -> Result<ImportReport, VaultKitError> {
    let mut bridge =
        VaultBridge::new(Arc::clone(coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default());
    bridge.import_mem_palace(
        root,
        handle,
        NOW,
        &MemPalaceChromaAdapter::new(),
        None,
        EncodeSpeed::Foreground,
    )
}

/// What the estate holds, read through the public coordinator surfaces: every drawer (tombstoned
/// rows included), every tunnel, every KG fact (retired included), and every receipt the VaultKit
/// agent has filed. A refused import that wrote anything, a receipt included, changes a count.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct EstateCounts {
    drawers: usize,
    tunnels: usize,
    kg_facts: usize,
    receipts: usize,
}

/// The estate's counts now. The receipt read caps at ten entries, which is more than any test
/// here files.
pub(super) fn estate_counts(coord: &EstateCoordinator, handle: &EstateHandle) -> EstateCounts {
    EstateCounts {
        drawers: coord.all_drawers(handle).expect("all_drawers").len(),
        tunnels: coord.all_tunnels(handle).expect("all_tunnels").len(),
        kg_facts: coord
            .estate_for(handle)
            .expect("estate_for")
            .all_kg_facts_including_retired()
            .expect("all_kg_facts_including_retired")
            .len(),
        receipts: coord
            .diary_entries(handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
            .expect("diary_entries")
            .len(),
    }
}

/// Run `body` with a seam that refuses every routed open with rc 21. The seam is returned so the
/// test can read how many times its initialiser ran. The initialiser runs on the first read, so a
/// count of zero means no open reached the seam.
pub(super) fn with_refusing_seam<T>(body: impl FnOnce() -> T) -> (T, Arc<SqliteInitializeOverride>) {
    let seam = Arc::new(SqliteInitializeOverride::new(|| RC));
    let out = with_sqlite_initialize_override(Arc::clone(&seam), body);
    (out, seam)
}

/// Assert the typed refusal through the public `Error` API, preserving rc, verbatim Display and
/// the absence of any file-name, open-failure or VaultKit prefix. Check the source rather than
/// matching the new variant so these real-path regression gates also compile with base production;
/// the mapper unit test in `error.rs` separately pins the named `SqliteInitializeRefused` case.
pub(super) fn assert_refused(err: &VaultKitError, seam: &SqliteInitializeOverride) {
    assert!(
        seam.initialiser_runs() >= 1,
        "the open must reach the seam: the initialiser ran {} times",
        seam.initialiser_runs()
    );
    let source = err.source().and_then(|s| s.downcast_ref::<StorageError>());
    assert_eq!(
        source,
        Some(&StorageError::SqliteInitializeFailed { rc: RC }),
        "source() must retain the typed StorageError and original rc, got {err:?}"
    );
    assert!(
        !matches!(err, VaultKitError::AdapterError(_)),
        "an initialization refusal must not be flattened into AdapterError: {err:?}"
    );
    let text = err.to_string();
    assert_eq!(text, REFUSAL_RC21, "the Display is the StorageError's text, verbatim");
    for forbidden in [
        "VaultKit",
        "not found",
        "cannot open",
        "chroma.sqlite3",
        "knowledge_graph.sqlite3",
    ] {
        assert!(!text.contains(forbidden), "the refusal text must not carry `{forbidden}`: {text}");
    }
}
