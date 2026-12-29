//! Generated-column check shared by both backends.

use persistence_kit::{
    ColumnDeclaration, ColumnType, GeneratedColumn, GeneratedExpression, Storage, TableDeclaration,
    TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::*;
use super::support_tables::*;

pub(super) fn check_update_carries_post_update_generated_column(storage: &dyn Storage) {
    const GENS: &str = "gens";
    let table = TableDeclaration::new(
        GENS,
        vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::text("grp"),
            ColumnDeclaration::bitmap("flags"),
            ColumnDeclaration::int("bias"),
        ],
        vec!["id".to_string()],
    )
    .with_generated_columns(vec![GeneratedColumn::new(
        "mix",
        ColumnType::Int,
        GeneratedExpression::BitOr(
            Box::new(GeneratedExpression::Column("flags".into())),
            Box::new(GeneratedExpression::Column("bias".into())),
        ),
    )]);
    open_with(storage, vec![table]);
    let biases: BTreeMap<Uuid, i64> =
        [0x10, 0x20, 0x40].into_iter().map(|bias| (Uuid::new_v4(), bias)).collect();
    for (id, bias) in &biases {
        let row = BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(*id)),
            ("grp".to_string(), text("g")),
            ("flags".to_string(), TypedValue::Bitmap(0x1)),
            ("bias".to_string(), TypedValue::Int(*bias)),
        ]);
        storage.row_store().insert(GENS, row).expect("seed a row");
    }
    let rx = observe(storage, GENS);
    let count = storage
        .row_store()
        .update(
            GENS,
            BTreeMap::from([("flags".to_string(), TypedValue::Bitmap(0x2))]),
            &eq(GENS, "grp", text("g")),
        )
        .expect("update the flags");
    assert_eq!(count, 3, "the update matches the three rows");

    let changes = changes_after(&rx, 3);
    assert_eq!(changes.len(), 3, "one change per row, got {changes:?}");
    for change in &changes {
        let id = change.row_key.expect("an update names its row");
        let row = read_one(storage, GENS, &eq(GENS, "id", TypedValue::Uuid(id)));
        assert_eq!(row.get("mix"), Some(&TypedValue::Int(0x2 | biases[&id])), "read-back mix");
        assert_eq!(change.values.as_ref(), Some(&row), "the change keyed {id} carries its row");
    }
}
