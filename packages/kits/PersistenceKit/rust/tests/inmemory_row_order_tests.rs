// codechi:test zit
//! RowStore InMemory ORDER BY uses the dataset sort order (PERSISTENCEKIT_SPEC
//! I-26, B-4): NaN, -0.0 and mixed types in one column sort deterministically,
//! with no `sort_by` panic. The expected order is the one the Swift port
//! produces (`InMemoryRowStoreSortOrderTests`). Every value in the column is
//! distinct, so no tie decides the order. `limit` is `Option<usize>` here, so
//! there is no negative-limit case in this file.

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::predicate::{OrderClause, OrderDirection};
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::types::TypedValue;
use persistence_kit::Column;
use std::collections::BTreeMap;
use uuid::Uuid;

/// The column values in the expected ascending order, with the row label each
/// is stored under. The labels are inserted in a scrambled order below.
fn expected_ascending() -> Vec<(&'static str, TypedValue)> {
    vec![
        ("null", TypedValue::Null),
        ("true", TypedValue::Bool(true)),
        ("neg-inf", TypedValue::Float(f64::NEG_INFINITY)),
        ("neg-zero", TypedValue::Float(-0.0)),
        ("pos-zero", TypedValue::Float(0.0)),
        ("int-1", TypedValue::Int(1)),
        ("float-2.5", TypedValue::Float(2.5)),
        ("int-3", TypedValue::Int(3)),
        ("pos-inf", TypedValue::Float(f64::INFINITY)),
        ("nan", TypedValue::Float(f64::NAN)),
        ("text-a", TypedValue::Text("a".into())),
        ("text-b", TypedValue::Text("b".into())),
    ]
}

fn storage_with_rows() -> InMemoryStorage {
    let storage = InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    ));
    let schema = SchemaDeclaration::new(
        "RowOrderTestKit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::text("label"),
                // InMemory stores any TypedValue whatever the declared type.
                ColumnDeclaration::float("v").nullable(),
            ],
            vec!["label".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");
    let rows = expected_ascending();
    // Scrambled insert order: a stride through the list.
    for i in 0..rows.len() {
        let (label, value) = &rows[(i * 5) % rows.len()];
        let mut m = BTreeMap::new();
        m.insert("label".to_string(), TypedValue::Text((*label).into()));
        m.insert("v".to_string(), value.clone());
        storage.row_store().insert("items", m).expect("insert");
    }
    storage
}

fn labels(storage: &InMemoryStorage, direction: OrderDirection, limit: Option<usize>) -> Vec<String> {
    let order = [OrderClause::new(Column::new("items", "v"), direction)];
    storage
        .row_store()
        .query("items", None, &order, limit, None)
        .expect("query")
        .iter()
        .map(|r| match r.get("label") {
            Some(TypedValue::Text(s)) => s.clone(),
            other => panic!("label {other:?}"),
        })
        .collect()
}

#[test]
fn row_store_order_by_is_the_dataset_sort_order() {
    let storage = storage_with_rows();
    let want: Vec<String> = expected_ascending().iter().map(|(l, _)| l.to_string()).collect();
    assert_eq!(labels(&storage, OrderDirection::Ascending, None), want);
    let mut desc = want.clone();
    desc.reverse();
    assert_eq!(labels(&storage, OrderDirection::Descending, None), desc);
    assert_eq!(labels(&storage, OrderDirection::Ascending, Some(3)), want[..3].to_vec());
}
