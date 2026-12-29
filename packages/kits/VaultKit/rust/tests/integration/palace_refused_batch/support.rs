//! The palace fixtures, the held-storage estate and the import, lineage and receipt helpers the
//! refused-batch tests share. Past 150 lines: the two SQL schemas and the helpers are one fixture
//! set that every test file in this folder reads.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle, EncodeSpeed};
use locus_kit::{
    adjectives::State, drawer::Drawer, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials,
};
use persistence_kit::{inmemory::InMemoryStorage, Column, Storage, StoragePredicate, TypedValue};
use rusqlite::params;
use uuid::Uuid;
use vault_kit::palace_bridge::PalaceBridge;
use vault_kit::{ImportReport, VaultBridge, VaultKitError};

/// Fixed operation instant (epoch milliseconds), so the receipt's `occurredAt` is deterministic.
pub(super) const NOW: i64 = 1_765_000_000_000;

/// Chroma drawers in the palace fixture: the smallest count that lets one row be refused while
/// another row is updated.
pub(super) const ROWS: usize = 2;

/// Embedding id of the first chroma row. Its lineage is the one the refusal tests pend.
pub(super) const ALPHA: &str = "palace-doc-alpha";

/// Embedding id of the second chroma row.
pub(super) const BETA: &str = "palace-doc-beta";

/// Entity id in `knowledge_graph.sqlite3`. Its lineage is the one the KG refusal test pends.
pub(super) const ENTITY: &str = "entity-alpha";

/// The chroma tables MemPalace writes, with the one collection and its metadata segment that the
/// import reads. The schema matches `make_exportability_chroma` in `src/palace_bridge_tests/support.rs`.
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

/// The knowledge-graph tables the import reads. `triples` is empty in every fixture here, but the
/// import prepares a statement against it, so it must exist. The schema matches the one in `src/palace_bridge_tests/kg_fact_dedup.rs`.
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

/// An estate over a storage the test holds, so a stored row's bitmap can be written through
/// `row_store()`. The estate writes through the same storage, so the write is visible to it.
pub(super) fn open_on_held_storage() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let shared: Arc<dyn Storage> = storage.clone();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, NOW, None)
            .expect("InMemoryDrawerStore::with_storage"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("palace-refused-batch-tests"), 0, 100)
        .expect("open estate");
    (coord, handle, shared)
}

/// Write `<root>/palace/chroma.sqlite3` with `ROWS` drawers, each carrying `exportability`. The
/// content of each row is fixed, so a re-import that changes only the label reaches the update
/// path with unchanged content.
pub(super) fn write_chroma_palace(root: &Path, exportability: &str) {
    let palace_dir = root.join("palace");
    std::fs::create_dir_all(&palace_dir).expect("create palace dir");
    let conn = persistence_kit::sqlite_open_v2(
        palace_dir.join("chroma.sqlite3"),
        rusqlite::OpenFlags::default(),
    )
    .expect("SQLite initialization must succeed")
    .expect("open chroma fixture");
    conn.execute_batch(CHROMA_SCHEMA).expect("chroma schema");
    let rows = [
        (1_i64, ALPHA, "Alpha drawer body, identical across imports."),
        (2_i64, BETA, "Beta drawer body, identical across imports."),
    ];
    assert_eq!(rows.len(), ROWS, "fixture: the row table matches ROWS");
    for (id, embedding_id, document) in rows {
        conn.execute(
            "INSERT INTO embeddings (id, segment_id, embedding_id, seq_id) \
             VALUES (?1, 'seg-1', ?2, x'00')",
            params![id, embedding_id],
        )
        .expect("embedding row");
        conn.execute(
            "INSERT INTO embedding_metadata (id, key, string_value) \
             VALUES (?1, 'chroma:document', ?2)",
            params![id, document],
        )
        .expect("document metadata row");
        conn.execute(
            "INSERT INTO embedding_metadata (id, key, string_value) \
             VALUES (?1, 'exportability', ?2)",
            params![id, exportability],
        )
        .expect("exportability metadata row");
    }
}

/// Set every chroma row's exportability label to `exportability`, leaving the content alone.
/// The import's connection is closed when `import_palace` returns, so this write does not race it.
pub(super) fn relabel_chroma_palace(root: &Path, exportability: &str) {
    let conn = persistence_kit::sqlite_open_v2(
        root.join("palace").join("chroma.sqlite3"),
        rusqlite::OpenFlags::default(),
    )
    .expect("SQLite initialization must succeed")
    .expect("open chroma fixture");
    conn.execute(
        "UPDATE embedding_metadata SET string_value = ?1 WHERE key = 'exportability'",
        params![exportability],
    )
    .expect("relabel chroma rows");
}

/// Write `<root>/knowledge_graph.sqlite3` with one entity, named `name`.
pub(super) fn write_kg_palace(root: &Path, name: &str) {
    std::fs::create_dir_all(root).expect("create palace root");
    let conn = persistence_kit::sqlite_open_v2(
        root.join("knowledge_graph.sqlite3"),
        rusqlite::OpenFlags::default(),
    )
    .expect("SQLite initialization must succeed")
    .expect("open kg fixture");
    conn.execute_batch(KG_SCHEMA).expect("kg schema");
    conn.execute(
        "INSERT INTO entities (id, name, type, properties, created_at) \
         VALUES (?1, ?2, 'concept', '{}', NULL)",
        params![ENTITY, name],
    )
    .expect("entity row");
}

/// Rename the one entity in `<root>/knowledge_graph.sqlite3` to `name`.
pub(super) fn rename_kg_entity(root: &Path, name: &str) {
    let conn = persistence_kit::sqlite_open_v2(
        root.join("knowledge_graph.sqlite3"),
        rusqlite::OpenFlags::default(),
    )
    .expect("SQLite initialization must succeed")
    .expect("open kg fixture");
    conn.execute(
        "UPDATE entities SET name = ?1 WHERE id = ?2",
        params![name, ENTITY],
    )
    .expect("rename entity");
}

pub(super) fn import(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    root: &Path,
) -> Result<ImportReport, VaultKitError> {
    PalaceBridge::new(Arc::clone(coord)).import_palace(root, handle, NOW, None, EncodeSpeed::Foreground)
}

pub(super) fn lineage_drawers(coord: &EstateCoordinator, handle: &EstateHandle, lineage_id: Uuid) -> Vec<Drawer> {
    coord
        .all_drawers(handle)
        .expect("all_drawers")
        .into_iter()
        .filter(|d| d.lineage_id == lineage_id)
        .collect()
}

/// Set the head of `lineage_id` to Pending. The low six bits of the adjective bitmap hold the
/// state, and the upper bits are kept. The write goes to the same storage the estate reads, so the
/// next import's capture meets a pending head.
pub(super) fn pend_head(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    storage: &Arc<dyn Storage>,
    lineage_id: Uuid,
) {
    let rows = lineage_drawers(coord, handle, lineage_id);
    assert_eq!(rows.len(), 1, "fixture: the lineage holds exactly one drawer after import 1");
    let head = &rows[0];
    storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([(
                "adjectiveBitmap".to_string(),
                TypedValue::Bitmap((head.adjective_bitmap & !63) | State::Pending.raw_value()),
            )]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(head.id.clone())),
        )
        .expect("make the head pending");
    let readback = lineage_drawers(coord, handle, lineage_id);
    assert_eq!(
        readback[0].adjective_bitmap & 63,
        State::Pending.raw_value(),
        "fixture: the head must read back as pending before the re-import"
    );
}

/// The receipt entries in the estate's diary under the VaultKit agent. The palace receipt is
/// filed under the same agent name as the vault receipt.
pub(super) fn receipts(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    coord
        .diary_entries(handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts")
        .into_iter()
        .map(|r| r.entry)
        .collect()
}
