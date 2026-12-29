//! The fixture palace, the lookups over its notes and the estate and temp-palace helpers the
//! MemPalace adapter tests share.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::common::TempPath;

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};
use vault_kit::{MemPalaceChromaAdapter, NoteIR, VaultAdapter};

/// The fixture palace root, relative to the crate manifest.
pub(super) const FIXTURE_PALACE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../Tests/VaultKitTests/Fixtures/mempalace"
);

/// Fixed operation instant (ms) so the bridge import is deterministic.
pub(super) const NOW: i64 = 1_765_000_000_000;

pub(super) fn fixture_notes() -> Vec<NoteIR> {
    MemPalaceChromaAdapter::new()
        .to_ir(Path::new(FIXTURE_PALACE))
        .expect("fixture palace must read")
}

pub(super) fn note<'a>(key: &str, notes: &'a [NoteIR]) -> &'a NoteIR {
    notes
        .iter()
        .find(|n| n.stable_source_key == key)
        .unwrap_or_else(|| panic!("note {key} must exist"))
}

pub(super) fn fm(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("mempalace-tests"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Copy the fixture palace into a fresh temp directory so a test can
/// oversize or corrupt one store without touching the shared fixture that
/// every other test in both ports asserts against.
pub(super) fn temporary_palace_copy() -> TempPath {
    let root = TempPath::dir("mempalace-bounds");
    let src = std::path::Path::new(FIXTURE_PALACE);
    std::fs::create_dir_all(root.path().join("palace")).expect("create palace dir");
    std::fs::copy(
        src.join("palace/chroma.sqlite3"),
        root.path().join("palace/chroma.sqlite3"),
    )
    .expect("copy chroma");
    std::fs::copy(
        src.join("knowledge_graph.sqlite3"),
        root.path().join("knowledge_graph.sqlite3"),
    )
    .expect("copy kg");
    std::fs::copy(src.join("tunnels.json"), root.path().join("tunnels.json")).expect("copy tunnels");
    root
}

/// Replace the fixture KG triples with explicit test rows and no temporal siblings.
pub(super) fn replace_triples(root: &Path, rows: &[(&str, &str, &str, &str, &str)]) {
    let conn = persistence_kit::sqlite_open_v2(&root.join("knowledge_graph.sqlite3"), rusqlite::OpenFlags::default())
        .unwrap().unwrap();
    conn.execute("DELETE FROM triples", []).unwrap();
    for (id, subject, predicate, object, source) in rows {
        conn.execute("INSERT INTO triples (id, subject, predicate, object, source_drawer_id, confidence) VALUES (?1, ?2, ?3, ?4, ?5, NULL)", rusqlite::params![id, subject, predicate, object, source]).unwrap();
    }
}

/// Replace fixture tunnels with two records whose parts differ only by where a U+001F falls across a part boundary.
pub(super) fn replace_with_colliding_tunnels(root: &Path) {
    std::fs::write(root.join("tunnels.json"), r#"[
        {"id":"tunnel-a","source":{"wing":"mootx01","room":"decisions"},"target":{"wing":"target","room":"R"},"label":"x\u001fy"},
        {"id":"tunnel-b","source":{"wing":"mootx01","room":"decisions"},"target":{"wing":"target","room":"R\u001fx"},"label":"y"}
    ]"#).unwrap();
}

pub(super) struct KeylessCase {
    pub name: &'static str,
    pub entities: &'static [(Option<&'static str>, &'static str)],
    pub triples: &'static [Option<&'static str>],
    pub skipped: usize,
}

pub(super) const KEYLESS_CASES: &[KeylessCase] = &[
    KeylessCase { name: "empty entity", entities: &[(Some(""), "Gamma")], triples: &[], skipped: 1 },
    KeylessCase { name: "empty entity and name", entities: &[(Some(""), "")], triples: &[], skipped: 1 },
    KeylessCase { name: "null entity", entities: &[(None, "Delta")], triples: &[], skipped: 1 },
    KeylessCase { name: "empty triple", entities: &[], triples: &[Some("")], skipped: 1 },
    KeylessCase { name: "null triple", entities: &[], triples: &[None], skipped: 1 },
    KeylessCase {
        name: "combined", entities: &[(Some(""), "Gamma"), (None, "Delta"), (None, "Epsilon")],
        triples: &[Some(""), None], skipped: 5,
    },
];

/// A fresh palace containing the two normal KG rows and this case's keyless rows.
pub(super) fn keyless_palace(case: &KeylessCase) -> TempPath {
    let root = temporary_palace_copy();
    let chroma = persistence_kit::sqlite_open_v2(root.path().join("palace/chroma.sqlite3"), rusqlite::OpenFlags::default()).unwrap().unwrap();
    chroma.execute_batch("DELETE FROM embedding_metadata; DELETE FROM embeddings;").unwrap();
    std::fs::write(root.path().join("tunnels.json"), "[]").unwrap();
    let kg = persistence_kit::sqlite_open_v2(root.path().join("knowledge_graph.sqlite3"), rusqlite::OpenFlags::default()).unwrap().unwrap();
    // Same nullable primary keys as palace_refused_batch's KG_SCHEMA; the extra
    // optional columns are read by the NoteIR adapter.
    kg.execute_batch("DROP TABLE triples; DROP TABLE entities;
        CREATE TABLE triples (id TEXT PRIMARY KEY, subject TEXT NOT NULL DEFAULT '',
            predicate TEXT NOT NULL DEFAULT '', object TEXT NOT NULL DEFAULT '',
            valid_from TEXT, valid_to TEXT, confidence REAL, source_drawer_id TEXT NOT NULL DEFAULT '',
            source_closet TEXT, source_file TEXT, adapter_name TEXT, extracted_at TEXT);
        CREATE TABLE entities (id TEXT PRIMARY KEY, name TEXT, type TEXT, properties TEXT, created_at TEXT);
        INSERT INTO entities (id, name) VALUES ('normal-entity', 'Alpha');
        INSERT INTO triples (id, subject, predicate, object) VALUES ('normal-triple', 'Alpha', 'knows', 'Beta');").unwrap();
    for (id, name) in case.entities {
        kg.execute("INSERT INTO entities (id, name) VALUES (?1, ?2)", rusqlite::params![id, name]).unwrap();
    }
    for id in case.triples {
        kg.execute("INSERT INTO triples (id, subject, predicate, object) VALUES (?1, 'Bad', 'is', 'bad')", rusqlite::params![id]).unwrap();
    }
    root
}

/// The message of the error a bounded import produced.
pub(super) fn limit_error_message(result: Result<Vec<NoteIR>, vault_kit::VaultKitError>) -> String {
    match result {
        Ok(_) => panic!("expected the import limit to reject this palace"),
        Err(e) => e.to_string(),
    }
}
