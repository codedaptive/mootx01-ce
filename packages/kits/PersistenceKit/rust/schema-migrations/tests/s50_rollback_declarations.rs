// codechi:test zit

use persistence_kit::*;
use uuid::Uuid;
use std::collections::BTreeMap;
use persistence_kit::schema::{ColumnDeclaration, Migration, SchemaOperation};
use crate::common::{ScratchDir, Scratched};

const KIT: &str = "Kit";

struct Declarations {
    primary: Option<(String, i32)>,
    tables: Vec<String>,
    indices: Vec<String>,
    owners: BTreeMap<String, String>,
}

fn declarations(storage: &SqliteStorage) -> Declarations {
    let (schema, owners) = storage.registered_schema_for_test();
    let schema = schema.as_ref();
    Declarations {
        primary: schema.map(|s| (s.kit_id.clone(), s.version)),
        tables: schema.map_or_else(Vec::new, |s| {
            s.tables.iter().map(|t| format!("{t:?}")).collect()
        }),
        indices: schema.map_or_else(Vec::new, |s| {
            s.indices.iter().map(|i| format!("{i:?}")).collect()
        }),
        owners,
    }
}

fn assert_restored(before: &Declarations, after: &Declarations) {
    assert_eq!(
        after.primary, before.primary,
        "inner.schema: the registered primary schema must be restored"
    );
    assert_eq!(
        after.tables, before.tables,
        "inner.schema.tables must be restored to the tables the level began with"
    );
    assert_eq!(
        after.indices, before.indices,
        "inner.schema.indices must be restored to the indices the level began with"
    );
    assert_eq!(
        after.owners, before.owners,
        "inner.table_kit_ids must be restored to the owners the level began with"
    );
}

fn fresh_storage(tag: &str) -> Scratched<SqliteStorage> {
    let dir = ScratchDir::new(tag);
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    ))
    .expect("sqlite storage");
    Scratched::new(storage, dir)
}

fn deliberate_rollback() -> StorageError {
    StorageError::BackendError {
        underlying: "deliberate rollback in a declaration rollback test".to_string(),
    }
}

fn drawers() -> TableDeclaration {
    TableDeclaration::new("drawers", vec![ColumnDeclaration::uuid("id")], vec!["id".to_string()])
}

fn nodes() -> TableDeclaration {
    TableDeclaration::new("nodes", vec![ColumnDeclaration::uuid("id")], vec!["id".to_string()])
}

fn drawers_id_index() -> IndexDeclaration {
    IndexDeclaration::new("drawers_id_idx", "drawers", vec!["id".to_string()])
}

fn base_layout() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 1, vec![drawers(), nodes()]).with_indices(vec![drawers_id_index()])
}

fn grown_layout() -> SchemaDeclaration {
    let payload = ColumnDeclaration::uuid("payload_id").nullable();
    SchemaDeclaration::new(
        KIT,
        2,
        vec![
            TableDeclaration::new(
                "drawers",
                vec![ColumnDeclaration::uuid("id"), payload.clone()],
                vec!["id".to_string()],
            ),
            nodes(),
            TableDeclaration::new(
                "tags",
                vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("label")],
                vec!["id".to_string()],
            ),
        ],
    )
    .with_indices(vec![
        drawers_id_index(),
        IndexDeclaration::new("drawers_payload_idx", "drawers", vec!["payload_id".to_string()]),
    ])
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn {
            table: "drawers".to_string(),
            column: payload,
        }],
    }])
}

fn dropping_nodes_layout() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 2, vec![drawers()])
        .with_indices(vec![drawers_id_index()])
        .with_migrations(vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::DropTable { name: "nodes".to_string() }],
        }])
}

#[path = "rollback_cases.rs"]
mod rollback_cases;
