use crate::upgrade_support::upgrade_at;
use corpus_kit::CorpusIndexStateStore;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

use crate::scratch;
use crate::shared_rows_retained_index::{
    checkpoint, index_entry, open_read_only, open_sqlite, populate_pre_index_estate, raw_rows,
    version_one_declaration, INDEX_NAME, KIT_ID, NOW, RETAINED_MASK,
    RETAINED_QUERY, WHERE_FRAGMENT,
};
use scratch::ScratchDir;

#[test]
fn migrate_fresh_sqlite_file_creates_shared_rows_retained_partial_index() {
    let scratch = ScratchDir::new("sharedrows-fresh");
    let path = scratch.file(&format!("ixstate-{}.sqlite3", Uuid::new_v4()));
    {
        let storage = open_sqlite(&path);
        storage
            .migrate(&CorpusIndexStateStore::schema_declaration())
            .expect("migrate fresh file");
    }
    let conn = open_read_only(&path);
    let entry = index_entry(&conn, INDEX_NAME);
    assert!(entry.is_some(), "sqlite_master has no index named {INDEX_NAME}");
    let (tbl_name, sql) = entry.expect("checked above");
    assert_eq!(tbl_name, "corpus_index_state", "index is on the wrong table");
    let sql = sql.unwrap_or_default();
    assert!(
        sql.contains(WHERE_FRAGMENT),
        "index DDL lacks the predicate {WHERE_FRAGMENT:?}; sql was: {sql}"
    );
}

#[test]
fn migrate_populated_estate_adds_index_and_keeps_rows_at_version_five() {
    let scratch = ScratchDir::new("sharedrows-populated");
    let path = scratch.file(&format!("ixstate-{}.sqlite3", Uuid::new_v4()));
    populate_pre_index_estate(&path);
    let before = raw_rows(&open_read_only(&path));
    assert_eq!(before.len(), 4, "pre-index estate should hold four rows");

    {
        let storage = open_sqlite(&path);
        assert!(storage.open_existing(&CorpusIndexStateStore::schema_declaration()).is_err());
        upgrade_at(Arc::clone(&storage), NOW).unwrap();
        assert_eq!(storage.current_schema_version_for(KIT_ID).unwrap(), 5);
    }

    let conn = open_read_only(&path);
    assert!(
        index_entry(&conn, INDEX_NAME).is_some(),
        "reopen with the real declaration did not create {INDEX_NAME}"
    );
    let after = raw_rows(&conn);
    assert_eq!(after, before, "reopen must not change any checkpoint row");
}

#[test]
fn explain_plan_uses_shared_rows_retained_index_only_for_its_predicate() {
    let scratch = ScratchDir::new("sharedrows-plan");
    let path = scratch.file(&format!("ixstate-{}.sqlite3", Uuid::new_v4()));
    populate_pre_index_estate(&path);
    upgrade_at(open_sqlite(&path), NOW).unwrap();

    let conn = open_read_only(&path);
    let plan = |mask: i64| -> Vec<String> {
        let mut stmt = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {RETAINED_QUERY}"))
            .expect("prepare explain");
        stmt.query_map(rusqlite::params![mask, mask], |row| row.get::<_, String>(3))
            .expect("run explain")
            .map(|detail| detail.expect("plan row"))
            .collect()
    };

    let retained = plan(RETAINED_MASK);
    assert!(
        retained.iter().any(|detail| detail.contains(INDEX_NAME)),
        "mask {RETAINED_MASK} plan does not use {INDEX_NAME}: {retained:?}"
    );

    let control = plan(1);
    assert!(
        !control.iter().any(|detail| detail.contains(INDEX_NAME)),
        "mask 1 plan must not use {INDEX_NAME} (predicate not implied): {control:?}"
    );
}

#[test]
fn shared_rows_retained_content_ids_returns_exactly_the_owed_rows() {
    let scratch = ScratchDir::new("sharedrows-sweep");
    let path = scratch.file(&format!("ixstate-{}.sqlite3", Uuid::new_v4()));
    populate_pre_index_estate(&path);
    upgrade_at(open_sqlite(&path), NOW).unwrap();

    let storage = open_sqlite(&path);
    storage
        .open_existing(&CorpusIndexStateStore::schema_declaration())
        .expect("open_existing index-state declaration");
    let store = CorpusIndexStateStore::new(Arc::clone(&storage));
    let owed = store
        .shared_rows_retained_content_ids()
        .expect("shared_rows_retained_content_ids");
    assert_eq!(owed, vec!["c".to_string(), "d".to_string()]);
}

#[test]
fn version_one_estate_migrates_gains_index_and_keeps_rows() {
    let scratch = ScratchDir::new("sharedrows-v1");
    let path = scratch.file(&format!("ixstate-{}.sqlite3", Uuid::new_v4()));
    {
        let storage = open_sqlite(&path);
        storage.migrate(&version_one_declaration()).expect("migrate v1 declaration");
        for content_id in ["a", "b", "c"] {
            let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
            values.insert("content_id".into(), TypedValue::Text(content_id.to_string()));
            values.insert("revision".into(), TypedValue::Int(2));
            values.insert("digest".into(), TypedValue::Text(format!("digest-{content_id}")));
            values.insert("index_version".into(), TypedValue::Int(1));
            values.insert("applied_cursor".into(), TypedValue::Null);
            values.insert("updated_at".into(), TypedValue::Timestamp(NOW));
            storage
                .row_store()
                .upsert("corpus_index_state", values, &["content_id".to_string()])
                .expect("write v1 row");
        }
        assert_eq!(storage.current_schema_version_for(KIT_ID).expect("stored version"), 1);
    }
    assert!(
        index_entry(&open_read_only(&path), INDEX_NAME).is_none(),
        "the v1 estate must not carry {INDEX_NAME} before the reopen"
    );

    {
        let storage = open_sqlite(&path);
        assert!(storage.open_existing(&CorpusIndexStateStore::schema_declaration()).is_err());
        upgrade_at(Arc::clone(&storage), NOW).unwrap();
        assert_eq!(storage.current_schema_version_for(KIT_ID).unwrap(), 5);
        let store = CorpusIndexStateStore::new(Arc::clone(&storage));
        for content_id in ["a", "b", "c"] {
            let row = store
                .state(content_id)
                .expect("read row")
                .unwrap_or_else(|| panic!("row {content_id} vanished on the v1 open"));
            assert_eq!(row, checkpoint(content_id, 0), "row {content_id} after the v1 open");
        }
        store.soft_remove("c", NOW, true).expect("soft_remove after the ladder");
        assert_eq!(
            store.shared_rows_retained_content_ids().expect("sweep read"),
            vec!["c".to_string()]
        );
    }

    let conn = open_read_only(&path);
    assert!(index_entry(&conn, INDEX_NAME).is_some(), "the v1 open did not create {INDEX_NAME}");
    let mut stmt = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {RETAINED_QUERY}"))
        .expect("prepare explain");
    let plan: Vec<String> = stmt
        .query_map(rusqlite::params![RETAINED_MASK, RETAINED_MASK], |row| row.get::<_, String>(3))
        .expect("run explain")
        .map(|detail| detail.expect("plan row"))
        .collect();
    assert!(
        plan.iter().any(|detail| detail.contains(INDEX_NAME)),
        "mask {RETAINED_MASK} plan does not use {INDEX_NAME}: {plan:?}"
    );
    let integrity: Vec<String> = conn
        .prepare("PRAGMA integrity_check")
        .expect("prepare integrity_check")
        .query_map([], |row| row.get::<_, String>(0))
        .expect("run integrity_check")
        .map(|line| line.expect("integrity row"))
        .collect();
    assert_eq!(integrity, vec!["ok".to_string()], "integrity_check");
}
