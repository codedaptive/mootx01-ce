// codechi:test zit
//! Unit tests: projected queries.

use super::*;
use crate::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration, Storage,
    TableDeclaration, TypedValue,
};
use uuid::Uuid;

fn make_storage() -> crate::test_scratch::Scratched<SqliteStorage> {
    let scratch = crate::test_scratch::ScratchDir::new("proj");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite");
    let schema = SchemaDeclaration::new(
        "proj-test",
        1,
        vec![TableDeclaration::new(
            "docs",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("content"),
                ColumnDeclaration::text("room"),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");
    crate::test_scratch::Scratched::new(storage, scratch)
}

/// `query_projected` with a column list that omits `content` must return
/// rows that carry only the requested columns — the omitted blob column is
/// absent. This is the storage-layer hook the no-blob recall path needs.
#[test]
fn projected_query_omits_unselected_columns() {
    let storage = make_storage();
    let rs = Storage::row_store(&*storage);
    let mut v = std::collections::BTreeMap::new();
    v.insert("id".into(), TypedValue::Text("d1".into()));
    v.insert("content".into(), TypedValue::Text("secret body".into()));
    v.insert("room".into(), TypedValue::Text("kitchen".into()));
    rs.insert("docs", v).expect("insert");

    let rows = rs
        .query_projected("docs", &["id", "room"], None, &[], None, None)
        .expect("query_projected");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Text("d1".into())));
    assert_eq!(rows[0].get("room"), Some(&TypedValue::Text("kitchen".into())));
    // The content column was not selected, so it is absent from the row.
    assert!(
        rows[0].get("content").is_none(),
        "projected-away column must be absent; got {:?}",
        rows[0].get("content")
    );
}

/// An empty projection list means "no projection" — full rows are returned,
/// matching plain `query`.
#[test]
fn empty_projection_returns_full_rows() {
    let storage = make_storage();
    let rs = Storage::row_store(&*storage);
    let mut v = std::collections::BTreeMap::new();
    v.insert("id".into(), TypedValue::Text("d1".into()));
    v.insert("content".into(), TypedValue::Text("body".into()));
    v.insert("room".into(), TypedValue::Text("kitchen".into()));
    rs.insert("docs", v).expect("insert");

    let rows = rs
        .query_projected("docs", &[], None, &[], None, None)
        .expect("query_projected");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("content"), Some(&TypedValue::Text("body".into())));
}
