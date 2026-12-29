//! The S-88 and S-89 migrate targets: a failing first hop, a failing later hop, the side-table row.

use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support_records::*;

/// The S-88 (T1) target: the pinned first hop, plus `side_table` declared with its
/// final layout. Under S-88 `side_table` is created inside the first hop's
/// transaction, so the failed hop leaves it absent.
pub(super) fn first_hop_target() -> SchemaDeclaration {
    pinned_records_v2(vec![TableDeclaration::new(
        "side_table",
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("note")],
        vec!["id".to_string()],
    )])
}

/// The S-89 (T2) target. The 1 -> 2 hop adds a nullable `ref_id` to `records` and
/// commits. The 2 -> 3 hop adds `score`, then `tag`, a NOT NULL column with no
/// default, and fails at `tag`. `linked` is declared with its final layout, and the
/// committed 1 -> 2 hop creates it.
pub(super) fn later_hop_target() -> SchemaDeclaration {
    SchemaDeclaration::new(
        OWNER_KIT,
        3,
        vec![
            TableDeclaration::new(
                "records",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("name"),
                    ColumnDeclaration::uuid("ref_id").nullable(),
                    ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
                    ColumnDeclaration::uuid("tag"),
                ],
                vec!["id".to_string()],
            ),
            TableDeclaration::new(
                "linked",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::uuid("ref_id").nullable(),
                ],
                vec!["id".to_string()],
            ),
        ],
    )
    .with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::AddColumn {
                table: "records".to_string(),
                column: ColumnDeclaration::uuid("ref_id").nullable(),
            }],
        },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![
                SchemaOperation::AddColumn {
                    table: "records".to_string(),
                    column: ColumnDeclaration::int("score").with_default(TypedValue::Int(0)),
                },
                SchemaOperation::AddColumn {
                    table: "records".to_string(),
                    column: ColumnDeclaration::uuid("tag"),
                },
            ],
        },
    ])
}

/// The row T1 tries to write to `side_table`.
pub(super) fn side_table_row() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("note".to_string(), TypedValue::Text("written after the failed hop".to_string())),
    ])
}
