//! Setup for the inventory snapshot tests: the storages, the inventory schemas and the row builder.

use super::*;

pub(super) fn storage() -> InMemoryStorage {
    let storage = InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    ));
    storage
        .open(&SchemaDeclaration::new(
            "inventory-snapshot-tests",
            1,
            vec![
                TableDeclaration::new(
                    "drawers",
                    vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("body").nullable()],
                    vec!["id".to_owned()],
                ),
                TableDeclaration::new(
                    "nodes",
                    vec![ColumnDeclaration::text("id")],
                    vec!["id".to_owned()],
                ),
            ],
        ))
        .unwrap();
    storage
}

pub(super) fn inventory_schema(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        kit_id,
        1,
        vec![
            TableDeclaration::new(
                "drawers",
                vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("body").nullable()],
                vec!["id".to_owned()],
            ),
            TableDeclaration::new(
                "nodes",
                vec![ColumnDeclaration::text("id")],
                vec!["id".to_owned()],
            ),
        ],
    )
}

pub(super) fn typed_inventory_schema(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        kit_id,
        1,
        vec![
            TableDeclaration::new(
                "drawers",
                vec![
                    ColumnDeclaration::text("id"),
                    ColumnDeclaration::text("nullable_text").nullable(),
                    ColumnDeclaration::json("metadata").nullable(),
                    ColumnDeclaration::fingerprint("fingerprint").nullable(),
                ],
                vec!["id".to_owned()],
            ),
            TableDeclaration::new(
                "nodes",
                vec![ColumnDeclaration::text("id")],
                vec!["id".to_owned()],
            ),
        ],
    )
}

pub(super) fn sqlite_storage() -> SqliteStorage {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: ":memory:".to_owned(),
            busy_timeout_secs: 5.0,
        },
    ))
    .unwrap();
    storage.open(&inventory_schema("inventory-snapshot-sqlite-tests")).unwrap();
    storage
}

pub(super) fn row(id: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_owned(), TypedValue::Text(id.to_owned())),
        ("body".to_owned(), TypedValue::Text("bounded inventory row".to_owned())),
    ])
}
