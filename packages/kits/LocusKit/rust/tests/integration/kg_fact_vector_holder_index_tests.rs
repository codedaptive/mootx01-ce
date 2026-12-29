//! The holder-index pin for KGFact operational bit 14: on SQLite the
//! retired-fact-vector holder page and the holder count read the partial index
//! `idx_kg_facts_vector_holders_bytes`. The bit's own behaviour is pinned in
//! the unit group's `kg_fact_vectors_indexed_tests`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::kg_fact::KGFact;
use persistence_kit::sqlite_open_v2;

use crate::scratch::ScratchDir;

const NOW: i64 = 1_790_000_000;

fn fact(id: &str, operational: i64) -> KGFact {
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
struct TempDb {
    path: String,
    _scratch: ScratchDir,
}

impl TempDb {
    fn new(label: &str) -> Self {
        let scratch = ScratchDir::new(&format!("kg-fact-vectors-{label}"));
        let path = scratch.file("kg_fact_vectors.sqlite");
        TempDb { path, _scratch: scratch }
    }
}

/// On SQLite the holder page and the holder count read the partial index
/// `idx_kg_facts_vector_holders_bytes`, which holds only the holders, instead of
/// walking every kg_facts row.
#[test]
fn holder_reads_use_the_partial_index() {
    let db = TempDb::new("partial-index");
    {
        let store = SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).expect("sqlite store");
        // Production shape: many active facts with vectors, retired facts
        // already swept (bit clear), and two holders.
        for i in 0..200 {
            let id = format!("a{i:03}");
            store.add_kg_fact(&fact(&id, 0)).unwrap();
            store.set_fact_vectors_indexed(&id, true).unwrap();
        }
        for id in ["r1", "r2", "h1", "h2"] {
            store.add_kg_fact(&fact(id, 0)).unwrap();
            store.withdraw_kg_fact(id, "test", None, NOW).unwrap();
        }
        store.set_fact_vectors_indexed("r1", false).unwrap();
        store.set_fact_vectors_indexed("r2", false).unwrap();
        assert_eq!(store.retired_fact_vector_holders(10, None).unwrap(), vec!["h1".to_string(), "h2".to_string()]);
        assert_eq!(store.retired_fact_vector_holders(10, Some("h1")).unwrap(), vec!["h2".to_string()]);
        assert_eq!(store.count_retired_fact_vector_holders().unwrap(), 2);
    }
    // The statements PersistenceKit compiles for the two reads (the predicate
    // binds the cluster floor, then mask and mask).
    let conn = sqlite_open_v2(&db.path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap().unwrap();
    let floor = substrate_types::row_state::RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW as i64;
    let mask = KGFact::FACT_VECTORS_INDEXED_FLAG;
    let plan = |sql: &str| -> Vec<String> {
        let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
        stmt.query_map(rusqlite::params![floor, mask, mask], |row| row.get::<_, String>(3)).unwrap()
            .map(Result::unwrap).collect()
    };
    let page = plan(r#"SELECT "id" FROM "kg_facts" WHERE ("g_state_cluster" >= ?1 AND ("operationalBitmap" & ?2) = ?3) ORDER BY "id" ASC LIMIT 32"#);
    let count = plan(r#"SELECT COUNT(*) FROM "kg_facts" WHERE ("g_state_cluster" >= ?1 AND ("operationalBitmap" & ?2) = ?3)"#);
    assert!(page.iter().any(|d| d.contains("idx_kg_facts_vector_holders")), "page plan: {page:?}");
    assert!(count.iter().any(|d| d.contains("idx_kg_facts_vector_holders")), "count plan: {count:?}");
    assert!(!page.iter().any(|d| d.starts_with("SCAN")), "the page must not walk the table: {page:?}");
}
