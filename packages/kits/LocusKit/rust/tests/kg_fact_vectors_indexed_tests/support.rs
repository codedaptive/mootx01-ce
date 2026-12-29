//! Setup shared by the fact-vectors-indexed tests: the fact builder, the
//! scratch SQLite path and `each_store`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::kg_fact::KGFact;

use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_790_000_000;

pub(super) fn fact(id: &str, operational: i64) -> KGFact {
    let mut f = KGFact::new(
        id.to_string(),
        format!("s-{id}"),
        "p".to_string(),
        "o".to_string(),
        String::new(),
        NOW,
    );
    f.operational_bitmap = operational;
    f
}

/// A SQLite path inside a per-test scratch directory. The directory, and the
/// `-wal` / `-shm` siblings inside it, are removed when the guard drops. Bind
/// the guard before any store opened on `path`: locals drop in reverse order,
/// so the store closes before the directory goes.
pub(super) struct TempDb {
    pub(super) path: String,
    pub(super) _scratch: ScratchDir,
}

impl TempDb {
    pub(super) fn new(label: &str) -> Self {
        let scratch = ScratchDir::new(&format!("kg-fact-vectors-{label}"));
        let path = scratch.file("kg_fact_vectors.sqlite");
        TempDb { path, _scratch: scratch }
    }
}

/// Every test body runs against both stores.
pub(super) fn each_store(label: &str, body: impl Fn(&dyn DrawerStore)) {
    let db = TempDb::new(label);
    let sqlite = SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).expect("sqlite store");
    body(&sqlite);
    let memory = InMemoryDrawerStore::new(NOW, None).expect("in-memory store");
    body(&memory);
}
