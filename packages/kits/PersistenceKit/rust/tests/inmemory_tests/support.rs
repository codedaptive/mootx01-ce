//! Setup for the in-memory tests: the drawer, generated-column, append-only and comparator stores.

use super::*;

pub(super) fn make_storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("content"),
                ColumnDeclaration::bitmap("flags"),
                ColumnDeclaration::int("priority"),
            ],
            vec!["id".to_string()],
        )],
    )
    .with_indices(vec![IndexDeclaration::new(
        "idx_drawers_priority",
        "drawers",
        vec!["priority".to_string()],
    )]);
    storage.open(&schema).expect("open");
    storage
}

pub(super) fn drawer_row(id: Uuid, content: &str, flags: i64, priority: i64) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".into(), TypedValue::Uuid(id));
    m.insert("content".into(), TypedValue::Text(content.into()));
    m.insert("flags".into(), TypedValue::Bitmap(flags));
    m.insert("priority".into(), TypedValue::Int(priority));
    m
}

pub(super) fn generated_storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let schema = SchemaDeclaration::new(
        "gen-kit",
        1,
        vec![TableDeclaration::new(
            "gen_items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::bitmap("flags"),
                ColumnDeclaration::text("name"),
            ],
            vec!["id".to_string()],
        )
        .with_generated_columns(vec![
            GeneratedColumn::new(
                "low_nibble",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::Column("flags".into())),
                    Box::new(GeneratedExpression::Literal(0x0F)),
                ),
            ),
            GeneratedColumn::new(
                "high_nibble",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::ShiftRight(
                        Box::new(GeneratedExpression::Column("flags".into())),
                        4,
                    )),
                    Box::new(GeneratedExpression::Literal(0x0F)),
                ),
            ),
            GeneratedColumn::new(
                "has_bit7",
                ColumnType::Bool,
                GeneratedExpression::NotEqual(
                    Box::new(GeneratedExpression::BitAnd(
                        Box::new(GeneratedExpression::Column("flags".into())),
                        Box::new(GeneratedExpression::Literal(0x80)),
                    )),
                    Box::new(GeneratedExpression::Literal(0)),
                ),
            ),
        ])],
    );
    storage.open(&schema).unwrap();
    storage
}

pub(super) fn append_only_storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let schema = SchemaDeclaration::new(
        "ledger-kit",
        1,
        vec![TableDeclaration::new(
            "ledger",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("entry"),
                ColumnDeclaration::int("amount"),
            ],
            vec!["id".to_string()],
        )
        .append_only()],
    );
    storage.open(&schema).unwrap();
    storage
}

pub(super) fn comparator_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "comparator-test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::blob("blob_col"),
                ColumnDeclaration::json("json_col"),
                ColumnDeclaration::fingerprint("fp_col"),
                // No Array ColumnType variant — InMemory does not validate
                // TypedValue against declared column type. Store arrays in a
                // blob column for schema purposes.
                ColumnDeclaration::blob("arr_col").nullable(),
            ],
            vec!["id".to_string()],
        )],
    )
}

pub(super) fn comparator_storage() -> InMemoryStorage {
    let s = InMemoryStorage::with_estate(Uuid::new_v4());
    s.open(&comparator_schema()).expect("open comparator schema");
    s
}
