use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::derivation_sync_storage::DerivationSyncStorage;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::*;
use uuid::Uuid;

#[test]
fn count_grouped_forwards_the_bases_grouped_rows() {
    let schema = SchemaDeclaration::new(
        "derivation-sync-storage-count-grouped",
        1,
        vec![TableDeclaration::new(
            "grouped_items",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("parent").nullable()],
            vec!["id".to_string()],
        )],
    );
    let base = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    base.open(&schema).unwrap();
    let rows = Storage::row_store(&*base);
    for (id, parent) in [
        ("1", TypedValue::Text("ABC".to_string())),
        ("2", TypedValue::Text("abc".to_string())),
        ("3", TypedValue::Text("abd".to_string())),
        ("4", TypedValue::Null),
        ("5", TypedValue::Text("B".to_string())),
    ] {
        rows.insert(
            "grouped_items",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Text(id.to_string())),
                ("parent".to_string(), parent),
            ]),
        )
        .unwrap();
    }
    let wrapper = DerivationSyncStorage::with_source_access(base, Arc::new(|_, _| Ok(true)));
    let grouped = wrapper
        .row_store()
        .count_grouped(
            "grouped_items",
            &GroupKey::AsciiLowercased("parent".to_string()),
            Some(&StoragePredicate::Lt(
                Column::new("grouped_items", "id"),
                TypedValue::Text("5".to_string()),
            )),
        )
        .unwrap();
    assert_eq!(
        grouped,
        vec![
            RowGroupCount { key: None, count: 1 },
            RowGroupCount { key: Some("abc".to_string()), count: 2 },
            RowGroupCount { key: Some("abd".to_string()), count: 1 },
        ]
    );
}
