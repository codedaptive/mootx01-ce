use persistence_kit::{
    Column, ColumnDeclaration, OrderClause, RowStore, SchemaDeclaration, StorageResult, StorageRow,
    TableDeclaration, TypedValue,
};
use uuid::Uuid;

pub(crate) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("SkipSummary", 1, vec![TableDeclaration::new(
        "drawers",
        vec![ColumnDeclaration::int("seq"), ColumnDeclaration::uuid("id"),
             ColumnDeclaration::timestamp("filed_at"), ColumnDeclaration::text("content"),
             ColumnDeclaration::text("keyID").nullable()],
        vec!["seq".into()],
    )])
}

pub(crate) fn scan(rows: &dyn RowStore, projected: bool) -> StorageResult<(Vec<StorageRow>, usize)> {
    let order = [OrderClause::ascending(Column::new("drawers", "seq"))];
    if projected {
        rows.query_projected_skip_corrupt("drawers", &["seq", "id", "filed_at", "content", "keyID"], None, &order, None, None)
    } else {
        rows.query_skip_corrupt("drawers", None, &order, None, None)
    }
}

pub(crate) fn check_good(rows: &[StorageRow], skipped: usize, expected: usize) {
    assert_eq!(skipped, expected);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("seq"), Some(&TypedValue::Int(0)));
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Uuid(Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap())));
    assert_eq!(rows[0].get("filed_at"), Some(&TypedValue::Timestamp(0)));
    assert_eq!(rows[0].get("content"), Some(&TypedValue::Text("good".into())));
    assert_eq!(rows[0].get("keyID"), Some(&TypedValue::Null));
}
