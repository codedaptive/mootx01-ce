// codechi:test zit

use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{Column, Storage, StoragePredicate};
use std::collections::BTreeMap;
use super::support::*;

#[test]
fn postgres_update_and_delete_return_the_affected_row_count() {
    let Some(url) = url() else { return };
    use persistence_kit::row_store::RowStore;
    use persistence_kit::IsolationLevel;
    let schema = SchemaDeclaration::new(
        "PostgresAffectedRowCount",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("tag"),
                ColumnDeclaration::text("note"),
            ],
            vec!["id".to_string()],
        )],
    );
    let (storage, _) = open_with(&url, &schema);
    let tag = |t: &str| StoragePredicate::Eq(Column::new("items", "tag"), TypedValue::Text(t.into()));
    let note = |n: &str| {
        let mut m = BTreeMap::new();
        m.insert("note".to_string(), TypedValue::Text(n.into()));
        m
    };
    let exercise = |rows: &dyn RowStore, label: &str| -> Result<(), StorageError> {
        for (id, t) in [("r1", "a"), ("r2", "a"), ("r3", "b")] {
            let mut m = BTreeMap::new();
            m.insert("id".to_string(), TypedValue::Text(id.into()));
            m.insert("tag".to_string(), TypedValue::Text(t.into()));
            m.insert("note".to_string(), TypedValue::Text("before".into()));
            rows.insert("items", m)?;
        }
        let updated = rows.update("items", note("after"), &tag("a"))?;
        let updated_none = rows.update("items", note("x"), &tag("none"))?;
        let deleted = rows.delete("items", &tag("a"))?;
        let deleted_again = rows.delete("items", &tag("a"))?;
        eprintln!("{label}: update {updated}, update-none {updated_none}, delete {deleted}, delete-again {deleted_again}");
        assert_eq!(updated, 2, "{label}: an update of 2 rows returns 2");
        assert_eq!(updated_none, 0, "{label}: an update of no row returns 0");
        assert_eq!(deleted, 2, "{label}: a delete of 2 rows returns 2");
        assert_eq!(deleted_again, 0, "{label}: a delete of no row returns 0");
        rows.delete("items", &tag("b"))?;
        Ok(())
    };
    exercise(storage.row_store().as_ref(), "pooled").expect("pooled pass");
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| exercise(txn.row_store().as_ref(), "transaction block"))
        .expect("transaction pass");
}
