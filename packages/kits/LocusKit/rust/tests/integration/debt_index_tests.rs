//! The span-encode duty's two debt reads and their counts, on SQLite:
//!   - drawers owed their span vectors (active, non-empty, bit 27 clear):
//!     `span_index_debt_batch` / `count_span_index_debt`;
//!   - facts owed their two vectors (Cluster A, bit 14 clear):
//!     `fact_vector_debt_batch` / `count_fact_vector_debt`.
//! Pinned: each read returns what a plain scan of the predicate returns, and
//! each is answered from its partial index (`idx_drawers_span_debt_bytes`,
//! `idx_drawers_span_debt_count`, `idx_kg_facts_vector_debt_bytes`,
//! `idx_kg_facts_vector_debt_count`) instead of walking the table. The three
//! counts (span debt, fact debt, retired fact-vector holders) are written with
//! literal values (`StoragePredicate::Literal`), so each reads its partial
//! index alone: no table column in its bytecode.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;
use rusqlite::types::Value;

use crate::debt_index_fixture::{column, estate, FACT_MASK, SPAN_MASK};

// The statements PersistenceKit compiles for the four reads.
const SPAN: &str = r#"("tombstonedAt" IS NULL AND "content" != ? AND ("operationalBitmap" & ?) = 0)"#;
const FACT: &str = r#"("g_state_cluster" < ? AND ("operationalBitmap" & ?) = 0)"#;

/// The counts bind nothing: each predicate is written as the literal text its
/// partial index's WHERE holds (`floor` is the active-cluster bound).
fn literals(floor: i64) -> [(String, &'static str, &'static str); 3] {
    [
        (format!(r#"("tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & {SPAN_MASK}) = 0)"#), "drawers", "idx_drawers_span_debt_count"),
        (format!(r#"("g_state_cluster" < {floor} AND ("operationalBitmap" & {FACT_MASK}) = 0)"#), "kg_facts", "idx_kg_facts_vector_debt_count"),
        (format!(r#"("g_state_cluster" >= {floor} AND ("operationalBitmap" & {FACT_MASK}) = {FACT_MASK})"#), "kg_facts", "idx_kg_facts_vector_holders_bytes"),
    ]
}

#[test]
fn debt_reads_use_the_partial_indices() {
    let (db, store) = estate(6_000, 50);
    let floor = substrate_types::row_state::RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW as i64;
    // Plain scans of the predicates, the index kept out of it.
    let owed_drawers = column(&db, &format!("SELECT id FROM drawers NOT INDEXED WHERE tombstonedAt IS NULL AND content <> '' AND (operationalBitmap & {SPAN_MASK}) = 0 ORDER BY id"), vec![], 0);
    let owed_facts = column(&db, &format!("SELECT id FROM kg_facts NOT INDEXED WHERE g_state_cluster < {floor} AND (operationalBitmap & {FACT_MASK}) = 0 ORDER BY id"), vec![], 0);
    assert!(owed_drawers.len() >= 164 && owed_facts.len() >= 164, "{} drawers, {} facts owed", owed_drawers.len(), owed_facts.len());
    assert_eq!(store.count_span_index_debt().unwrap(), owed_drawers.len());
    assert_eq!(store.count_fact_vector_debt().unwrap(), owed_facts.len());
    let ids = |v: Vec<Drawer>| v.into_iter().map(|d| d.id).collect::<Vec<_>>();
    let fact_ids = |v: Vec<KGFact>| v.into_iter().map(|f| f.id).collect::<Vec<_>>();
    assert_eq!(ids(store.span_index_debt_batch(64, None).unwrap()), owed_drawers[..64].to_vec());
    assert_eq!(ids(store.span_index_debt_batch(64, Some(&owed_drawers[99])).unwrap()), owed_drawers[100..164].to_vec());
    assert_eq!(fact_ids(store.fact_vector_debt_batch(64, None).unwrap()), owed_facts[..64].to_vec());
    assert_eq!(fact_ids(store.fact_vector_debt_batch(64, Some(&owed_facts[99])).unwrap()), owed_facts[100..164].to_vec());

    let text = |s: &str| Value::Text(s.to_string());
    let plans = [
        (format!(r#"SELECT * FROM "drawers" WHERE ({SPAN} AND "id" > ?) ORDER BY "id" ASC LIMIT 64"#), vec![text(""), Value::Integer(SPAN_MASK), text("")], "idx_drawers_span_debt_bytes"),
        (format!(r#"SELECT COUNT(*) FROM "drawers" WHERE ({})"#, literals(floor)[0].0), vec![], "idx_drawers_span_debt_count"),
        (format!(r#"SELECT * FROM "kg_facts" WHERE ({FACT} AND "id" > ?) ORDER BY "id" ASC LIMIT 64"#), vec![Value::Integer(floor), Value::Integer(FACT_MASK), text("")], "idx_kg_facts_vector_debt_bytes"),
        (format!(r#"SELECT COUNT(*) FROM "kg_facts" WHERE ({})"#, literals(floor)[1].0), vec![], "idx_kg_facts_vector_debt_count"),
        (format!(r#"SELECT COUNT(*) FROM "kg_facts" WHERE ({})"#, literals(floor)[2].0), vec![], "idx_kg_facts_vector_holders_bytes"),
    ];
    for (sql, bindings, index) in plans {
        let plan = column(&db, &format!("EXPLAIN QUERY PLAN {sql}"), bindings, 3);
        assert!(plan.iter().any(|d| d.contains(&format!("INDEX {index} ")) || d.ends_with(&format!("INDEX {index}"))), "{index}: {plan:?}");
        assert!(!plan.iter().any(|d| d.contains("TEMP B-TREE")), "no sort: {plan:?}");
    }
}

#[test]
fn debt_counts_are_index_only() {
    let (db, store) = estate(6_000, 50);
    let floor = substrate_types::row_state::RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW as i64;
    let holders: usize = column(&db, &format!("SELECT COUNT(*) FROM kg_facts NOT INDEXED WHERE g_state_cluster >= {floor} AND (operationalBitmap & {FACT_MASK}) != 0"), vec![], 0)[0].parse().unwrap();
    assert!(holders > 0);
    assert_eq!(store.count_retired_fact_vector_holders().unwrap(), holders);
    let root = |name: &str| column(&db, &format!("SELECT rootpage FROM sqlite_master WHERE name = '{name}'"), vec![], 0).remove(0);
    for (literal, table, index) in literals(floor) {
        // The literal each count writes is the one its index declares.
        let ddl = column(&db, &format!("SELECT sql FROM sqlite_master WHERE name = '{index}'"), vec![], 0);
        assert!(ddl.len() == 1 && ddl[0].ends_with(&format!(" WHERE {literal}")), "{index}: {ddl:?}");
        // Root pages tell a cursor on the table from a cursor on the index.
        let sql = format!(r#"EXPLAIN SELECT COUNT(*) FROM "{table}" WHERE ({literal})"#);
        let ops: Vec<(String, String, String)> = column(&db, &sql, vec![], 1).into_iter()
            .zip(column(&db, &sql, vec![], 2)).zip(column(&db, &sql, vec![], 3))
            .map(|((op, p1), p2)| (op, p1, p2)).collect();
        let table_cursors: Vec<&String> = ops.iter().filter(|o| o.0 == "OpenRead" && o.2 == root(table)).map(|o| &o.1).collect();
        assert!(ops.iter().any(|o| o.0 == "OpenRead" && o.2 == root(index)), "{index} opened: {ops:?}");
        assert!(!ops.iter().any(|o| o.0 == "Column" && table_cursors.contains(&&o.1)), "{index}: a table column is read: {ops:?}");
    }
}
