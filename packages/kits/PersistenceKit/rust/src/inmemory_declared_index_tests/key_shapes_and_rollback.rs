// codechi:test zit
//! Keyless, uuid-operand, unique and partial indexes, and rollback restoring the index.

use super::mutation_sites::assert_source_found;
use super::scan_helpers::{all_rows, counted, ids, query_counted, query_rows, scan};
use super::support::{EVENTS, ITEMS, KIT, col, eq, item, items_store, items_store_with, items_table, note_index, text};
use crate::error::StorageError;
use crate::inmemory::InMemoryStorage;
use crate::predicate::StoragePredicate;
use crate::schema::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};
use crate::storage::{IsolationLevel, Storage};
use crate::types::TypedValue;
use std::collections::BTreeMap;
use uuid::Uuid;

#[test]
fn keyless_table_with_a_declared_index_takes_the_index_path() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let table = TableDeclaration::new(
        EVENTS,
        vec![ColumnDeclaration::text("tag"), ColumnDeclaration::int("n")],
        Vec::new(),
    );
    storage
        .open(
            &SchemaDeclaration::new(KIT, 1, vec![table])
                .with_indices(vec![IndexDeclaration::new("idx_events_tag", EVENTS, vec!["tag".to_string()])]),
        )
        .expect("open events");
    let rows = storage.row_store();
    for i in 0..8 {
        rows.insert(
            EVENTS,
            BTreeMap::from([("tag".to_string(), text(&format!("t{}", i / 2))), ("n".to_string(), TypedValue::Int(i))]),
        )
        .expect("insert event");
    }
    let p = StoragePredicate::Eq(col(EVENTS, "tag"), text("t1"));
    let (found, evaluated) = counted(&storage, || query_rows(&storage, EVENTS, &p));
    assert_eq!(found.len(), 2);
    assert_eq!(evaluated, 2);
    assert_eq!(found, query_rows(&storage, EVENTS, &scan(&p)), "equals the scan, order included");
    let (removed, evaluated) = counted(&storage, || rows.delete(EVENTS, &p).expect("delete"));
    assert_eq!((removed, evaluated), (2, 2));
}

#[test]
fn uuid_operand_finds_the_uppercase_text_row_only() {
    let storage = items_store();
    let target = Uuid::from_u128(0xA0B0_C0D0);
    let mut upper_row = item(0);
    upper_row.insert("id".to_string(), text("u-upper"));
    upper_row.insert("source_id".to_string(), text(&target.to_string().to_uppercase()));
    let mut lower_row = item(0);
    lower_row.insert("id".to_string(), text("u-lower"));
    lower_row.insert("source_id".to_string(), text(&target.to_string()));
    let mut uuid_row = item(0);
    uuid_row.insert("id".to_string(), text("u-uuid"));
    uuid_row.insert("source_id".to_string(), TypedValue::Uuid(Uuid::from_u128(0xB0C0)));
    let rows = storage.row_store();
    rows.insert(ITEMS, upper_row).expect("insert upper");
    rows.insert(ITEMS, lower_row).expect("insert lower");
    rows.insert(ITEMS, uuid_row).expect("insert uuid");

    let p = eq("source_id", TypedValue::Uuid(target));
    let (found, evaluated) = query_counted(&storage, &p);
    assert_eq!(ids(&found), vec!["u-upper".to_string()], "the lowercase text is a different value");
    assert_eq!(evaluated, 1);
    assert_eq!(found, query_rows(&storage, ITEMS, &scan(&p)));

    let p = eq("source_id", text(&Uuid::from_u128(0xB0C0).to_string().to_uppercase()));
    let (found, evaluated) = query_counted(&storage, &p);
    assert_eq!(ids(&found), vec!["u-uuid".to_string()], "uppercase text finds the Uuid value");
    assert_eq!(evaluated, 1);
}

#[test]
fn unique_declared_index_with_duplicates_is_not_enforced_and_finds_both() {
    let unique_a = IndexDeclaration::new("idx_items_a_unique", ITEMS, vec!["a".to_string()]).unique();
    let storage = items_store_with(items_table(), vec![unique_a]);
    assert_eq!(all_rows(&storage, ITEMS).len(), 8, "duplicate values are accepted");
    let p = eq("a", text("a1"));
    let (found, evaluated) = query_counted(&storage, &p);
    assert_eq!(found.len(), 4);
    assert_eq!(evaluated, 4);
    assert_eq!(found, query_rows(&storage, ITEMS, &scan(&p)));
}

#[test]
fn unique_constraint_columns_are_indexed() {
    let table = items_table().with_unique_constraints(vec![vec!["note".to_string(), "b".to_string()]]);
    let storage = items_store_with(table, Vec::new());
    let (found, evaluated) = query_counted(&storage, &eq("note", text("n1")));
    assert_eq!(found.len(), 4);
    assert_eq!(evaluated, 4, "a unique-constraint column is indexed");
}

#[test]
fn partial_declared_index_equals_the_scan() {
    let partial = note_index().with_predicate(StoragePredicate::Eq(col(ITEMS, "n"), TypedValue::Int(0)));
    let storage = items_store_with(items_table(), vec![partial]);
    let p = eq("note", text("n1"));
    let (found, evaluated) = query_counted(&storage, &p);
    assert_eq!(found.len(), 4, "every row is indexed: the partial predicate is ignored for indexing");
    assert_eq!(evaluated, 4);
    assert_eq!(found, query_rows(&storage, ITEMS, &scan(&p)));
}

#[test]
fn rollback_restores_the_index_with_the_rows() {
    let storage = items_store();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        let updated = tx.row_store().update(
            ITEMS,
            BTreeMap::from([("source_id".to_string(), text("s9"))]),
            &eq("source_id", text("s1")),
        )?;
        assert_eq!(updated, 2);
        Err(StorageError::InvalidQuery { detail: "roll back after an indexed update".to_string() })
    });
    assert!(matches!(result, Err(StorageError::InvalidQuery { .. })), "{result:?}");
    assert_source_found(&storage, "s1", 2);
    assert_source_found(&storage, "s9", 0);
}
