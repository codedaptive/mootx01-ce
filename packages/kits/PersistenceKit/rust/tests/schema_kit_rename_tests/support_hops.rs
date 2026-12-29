//! The S-59 layouts: a ladder with a hole and a v2 whose hop fails.

use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};

/// The V1 target: `drawers` gains a nullable `payload_id` in its 2 -> 3 hop, and
/// a new `extra` table is declared. The ladder has a 0 -> 1 hop and a 2 -> 3 hop,
/// so stored version 1 has a hop below it and no hop starting at it: a hole. The
/// migrate must be refused before any hop runs and before any user table is
/// created.
///
/// The 0 -> 1 hop is what makes the hole real. A ladder whose only hop is 2 -> 3
/// reads as the base-CREATE convention at stored version 1 and opens instead.
pub(super) fn hole_layout(kit_id: &str) -> SchemaDeclaration {
    let payload_column = ColumnDeclaration::uuid("payload_id").nullable();
    SchemaDeclaration::new(
        kit_id,
        3,
        vec![
            TableDeclaration::new(
                "drawers",
                vec![ColumnDeclaration::uuid("id"), payload_column.clone()],
                vec!["id".to_string()],
            ),
            TableDeclaration::new(
                "nodes",
                vec![ColumnDeclaration::uuid("id")],
                vec!["id".to_string()],
            ),
            TableDeclaration::new(
                "extra",
                vec![ColumnDeclaration::uuid("id")],
                vec!["id".to_string()],
            ),
        ],
    )
    .with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::AddColumn {
                table: "drawers".to_string(),
                column: payload_column,
            }],
        },
    ])
}

/// The V2 target for the SQLite failing-hop tests (V2 and V4). The 1 -> 2 hop
/// adds the nullable `payload_id` to `drawers` and then runs a statement against a
/// table that does not exist. The hop therefore fails after its first operation
/// has already changed the database. The test then checks that neither that
/// change nor its declaration survives the failure.
///
/// The failing step is a `Custom` operation: an INSERT into a missing table, which
/// SQLite rejects. InMemory and PostgreSQL use the pinned `records` target
/// (`pinned_records_v2`) instead, so that their V2 twins share one first-hop
/// failure (K-631).
pub(super) fn layout_v2_failing_hop(kit_id: &str) -> SchemaDeclaration {
    const MISSING_TABLE_INSERT: &str = "INSERT INTO \"no_such_table\" (\"id\") VALUES (1)";
    let payload_column = ColumnDeclaration::uuid("payload_id").nullable();
    SchemaDeclaration::new(
        kit_id,
        2,
        vec![
            TableDeclaration::new(
                "drawers",
                vec![ColumnDeclaration::uuid("id"), payload_column.clone()],
                vec!["id".to_string()],
            ),
            TableDeclaration::new(
                "nodes",
                vec![ColumnDeclaration::uuid("id")],
                vec!["id".to_string()],
            ),
        ],
    )
    .with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![
                SchemaOperation::AddColumn {
                    table: "drawers".to_string(),
                    column: payload_column,
                },
                SchemaOperation::Custom {
                    sqlite: Some(MISSING_TABLE_INSERT.to_string()),
                    postgresql: Some(MISSING_TABLE_INSERT.to_string()),
                },
            ],
        },
    ])
}
