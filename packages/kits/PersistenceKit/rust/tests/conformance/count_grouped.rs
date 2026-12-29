use persistence_kit::{
    Column, ColumnDeclaration, ColumnType, GroupKey, RowGroupCount, SchemaDeclaration,
    StorageError, StoragePredicate, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::Factory;

pub fn count_grouped_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    let columns = vec![
        ColumnDeclaration::uuid("id"),
        ColumnDeclaration::text("parent").nullable(),
        ColumnDeclaration::int("n"),
    ];
    storage
        .open(&SchemaDeclaration::new(
            "ConformanceGroupedKit",
            1,
            vec![
                TableDeclaration::new("grouped_items", columns.clone(), vec!["id".to_string()]),
                TableDeclaration::new("grouped_empty", columns.clone(), vec!["id".to_string()]),
                TableDeclaration::new("grouped_forms", columns, vec!["id".to_string()]),
            ],
        ))
        .expect("open");
    let rows = storage.row_store();

    for (table, n, parent) in [
        ("grouped_items", 1, Some("ABC")),
        ("grouped_items", 2, Some("abc")),
        ("grouped_items", 3, Some("abd")),
        ("grouped_items", 4, None),
        ("grouped_items", 5, Some("B")),
        ("grouped_items", 6, Some("É")),
        ("grouped_items", 7, Some("é")),
        ("grouped_forms", 1, Some("e\u{301}")),
        ("grouped_forms", 2, Some("\u{e9}")),
        ("grouped_forms", 3, Some("\u{e9}")),
    ] {
        rows.insert(
            table,
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                (
                    "parent".to_string(),
                    parent.map_or(TypedValue::Null, |value| TypedValue::Text(value.to_string())),
                ),
                ("n".to_string(), TypedValue::Int(n)),
            ]),
        )
        .unwrap();
    }

    assert_eq!(
        rows.count_grouped("grouped_items", &GroupKey::Column("parent".to_string()), None)
            .unwrap(),
        vec![
            RowGroupCount { key: None, count: 1 },
            RowGroupCount { key: Some("ABC".to_string()), count: 1 },
            RowGroupCount { key: Some("B".to_string()), count: 1 },
            RowGroupCount { key: Some("abc".to_string()), count: 1 },
            RowGroupCount { key: Some("abd".to_string()), count: 1 },
            RowGroupCount { key: Some("É".to_string()), count: 1 },
            RowGroupCount { key: Some("é".to_string()), count: 1 },
        ],
        "{backend}: V1 column grouping"
    );
    assert_eq!(
        rows.count_grouped(
            "grouped_items",
            &GroupKey::AsciiLowercased("parent".to_string()),
            None,
        )
        .unwrap(),
        vec![
            RowGroupCount { key: None, count: 1 },
            RowGroupCount { key: Some("abc".to_string()), count: 2 },
            RowGroupCount { key: Some("abd".to_string()), count: 1 },
            RowGroupCount { key: Some("b".to_string()), count: 1 },
            RowGroupCount { key: Some("É".to_string()), count: 1 },
            RowGroupCount { key: Some("é".to_string()), count: 1 },
        ],
        "{backend}: V2 ASCII-lowercased grouping"
    );
    assert_eq!(
        rows.count_grouped(
            "grouped_items",
            &GroupKey::AsciiLowercased("parent".to_string()),
            Some(&StoragePredicate::Lt(
                Column::new("grouped_items", "n"),
                TypedValue::Int(4),
            )),
        )
        .unwrap(),
        vec![
            RowGroupCount { key: Some("abc".to_string()), count: 2 },
            RowGroupCount { key: Some("abd".to_string()), count: 1 },
        ],
        "{backend}: V3 predicate grouping"
    );

    for group_by in [
        GroupKey::Column("missing".to_string()),
        GroupKey::AsciiLowercased("missing".to_string()),
    ] {
        let result = rows
            .count_grouped("grouped_items", &group_by, None)
            .unwrap_err();
        assert!(
            matches!(
                result,
                StorageError::UndeclaredColumn { table, column }
                    if table == "grouped_items" && column == "missing"
            ),
            "{backend}: V4 undeclared grouping column"
        );
    }

    let result = rows
        .count_grouped("grouped_items", &GroupKey::Column("n".to_string()), None)
        .unwrap_err();
    assert!(
        matches!(
            result,
            StorageError::TypeMismatch { column, expected: ColumnType::Text, actual: _ }
                if column == "n"
        ),
        "{backend}: V5 non-text grouping column"
    );
    assert_eq!(
        rows.count_grouped("grouped_empty", &GroupKey::Column("parent".to_string()), None)
            .unwrap(),
        Vec::<RowGroupCount>::new(),
        "{backend}: V6 empty table"
    );

    let result = rows
        .count_grouped("grouped_missing", &GroupKey::Column("parent".to_string()), None)
        .unwrap_err();
    assert!(
        matches!(
            result,
            StorageError::UndeclaredColumn { table, column }
                if table == "grouped_missing" && column == "parent"
        ),
        "{backend}: V7 undeclared table"
    );

    for group_by in [
        GroupKey::Column("parent".to_string()),
        GroupKey::AsciiLowercased("parent".to_string()),
    ] {
        assert_eq!(
            rows.count_grouped("grouped_forms", &group_by, None).unwrap(),
            vec![
                RowGroupCount { key: Some("e\u{301}".to_string()), count: 1 },
                RowGroupCount { key: Some("\u{e9}".to_string()), count: 2 },
            ],
            "{backend}: V8 canonically equivalent forms stay apart for {group_by:?}"
        );
    }

    storage.close().unwrap();
}
