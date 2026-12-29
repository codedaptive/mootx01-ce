// codechi:test zit
//! Tunnel and KGFact add and query on `SqliteDrawerStore`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;
use locus_kit::tunnel::Tunnel;

use super::support::{NOW, TempDb, open_sqlite, tid};

// ---------------------------------------------------------------------------
// § 5 — Tunnel / KGFact / Diary CRUD (parity)
// ---------------------------------------------------------------------------

#[test]
fn add_tunnel_and_query_by_source_wing() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let mut t = Tunnel::new(
        "t1".to_string(),
        "w".to_string(),
        "k".to_string(),
        "w".to_string(),
        "p".to_string(),
        "supplies".to_string(),
        "alice".to_string(),
        NOW,
    );
    t.source_drawer_id = Some(tid("d1"));
    store.add_tunnel(&t).unwrap();
    let from = store.tunnels_from_wing("w").unwrap();
    assert_eq!(from.len(), 1);
    let to = store.tunnels_to_wing("w").unwrap();
    assert_eq!(to.len(), 1);
}

#[test]
fn add_kg_fact_and_kg_facts_for_drawer() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let f = KGFact::new(
        "f1".to_string(),
        "alice".to_string(),
        "livesIn".to_string(),
        "berlin".to_string(),
        tid("d1"),
        NOW,
    );
    store.add_kg_fact(&f).unwrap();
    let rows = store.kg_facts_for_drawer(&tid("d1")).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].subject, "alice");
}
