//! Setup shared by the incremental replication tests: schemas, storages and row builders.

use crate::generated_column::{GeneratedColumn, GeneratedExpression};
use crate::inmemory::InMemoryStorage;
use crate::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use crate::storage::Storage;
use crate::types::{ColumnType, TypedValue};
// BackendConfiguration and EstateConfiguration are named by full path in make_sqlite_storage.
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

// ── Synthetic schema ────────────────────────────────────────────────

pub(super) fn synthetic_schema() -> SchemaDeclaration {
    let items_table = TableDeclaration {
        name: "items".into(),
        columns: vec![
            ColumnDeclaration { name: "id".into(), column_type: ColumnType::Uuid, nullable: false, default_value: None, role: None },
            ColumnDeclaration { name: "adjective_bitmap".into(), column_type: ColumnType::Bitmap, nullable: false, default_value: None, role: None },
            ColumnDeclaration { name: "payload".into(), column_type: ColumnType::Blob, nullable: false, default_value: None, role: None },
            ColumnDeclaration { name: "tombstoned_at".into(), column_type: ColumnType::Timestamp, nullable: true, default_value: None, role: None },
        ],
        primary_key: vec!["id".into()],
        unique_constraints: vec![],
        generated_columns: vec![GeneratedColumn {
            name: "state_cluster".into(),
            column_type: ColumnType::Int,
            expression: GeneratedExpression::BitAnd(
                Box::new(GeneratedExpression::Column("adjective_bitmap".into())),
                Box::new(GeneratedExpression::Literal(0xF)),
            ),
        }],
        append_only: false,
        hashable: false,
    };

    let events_table = TableDeclaration {
        name: "events".into(),
        columns: vec![
            ColumnDeclaration { name: "topic_id".into(), column_type: ColumnType::Uuid, nullable: false, default_value: None, role: None },
            ColumnDeclaration { name: "seq".into(), column_type: ColumnType::Int, nullable: false, default_value: None, role: None },
            ColumnDeclaration { name: "hlc_stamp".into(), column_type: ColumnType::Hlc, nullable: false, default_value: None, role: None },
            ColumnDeclaration { name: "content".into(), column_type: ColumnType::Text, nullable: false, default_value: None, role: None },
        ],
        primary_key: vec!["topic_id".into(), "seq".into()],
        unique_constraints: vec![],
        generated_columns: vec![],
        append_only: true,
        hashable: false,
    };

    SchemaDeclaration {
        kit_id: "RustIncrementalTestKit".into(),
        version: 1,
        tables: vec![items_table, events_table],
        indices: vec![],
        migrations: vec![],
    }
}

pub(super) fn make_storage(schema: &SchemaDeclaration) -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(schema).expect("open failed");
    storage
}

pub(super) fn item_row(id: Uuid, bitmap: i64) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".into(), TypedValue::Uuid(id));
    m.insert("adjective_bitmap".into(), TypedValue::Bitmap(bitmap));
    m.insert("payload".into(), TypedValue::Blob(vec![0xDE, 0xAD]));
    m.insert("tombstoned_at".into(), TypedValue::Null);
    m
}

pub(super) fn event_row(topic_id: Uuid, seq: i64, hlc: HLC) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("topic_id".into(), TypedValue::Uuid(topic_id));
    m.insert("seq".into(), TypedValue::Int(seq));
    m.insert("hlc_stamp".into(), TypedValue::Hlc(hlc));
    m.insert("content".into(), TypedValue::Text("test".into()));
    m
}

/// A schema carrying one keyed table and one table with NO declared primary
/// key, for the unresolvable-cycle tests.
///
/// An empty `primary_key` is legal — the DDL emitter guards with
/// `if !decl.primary_key.is_empty()` and simply omits the PRIMARY KEY clause
/// in the SQLite schema emitter. Such a table cannot be reconciled: there is no
/// column set on which to compare a source row against a destination row, so
/// a change the session cannot key on it is unresolvable at every
/// granularity.
pub(super) fn pk_less_schema() -> SchemaDeclaration {
    let mut schema = synthetic_schema();
    schema.tables.push(TableDeclaration {
        name: "keyless".into(),
        columns: vec![
            ColumnDeclaration { name: "label".into(), column_type: ColumnType::Text, nullable: false, default_value: None, role: None },
            ColumnDeclaration { name: "counter".into(), column_type: ColumnType::Int, nullable: false, default_value: None, role: None },
        ],
        primary_key: vec![],
        unique_constraints: vec![],
        generated_columns: vec![],
        append_only: false,
        hashable: false,
    });
    schema
}

/// Open a durable SQLite estate in a scratch directory of its own, through
/// the public `SqliteStorage` surface; the directory is removed when the
/// returned guard drops, pass or fail.
pub(super) fn make_sqlite_storage(
    schema: &SchemaDeclaration,
) -> crate::test_scratch::Scratched<crate::sqlite::SqliteStorage> {
    let scratch = crate::test_scratch::ScratchDir::new("pk_encrypted_ir");
    let path = scratch.path().join("estate.sqlite");
    let config = crate::storage::EstateConfiguration::new(
        Uuid::new_v4(),
        crate::storage::BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = crate::sqlite::SqliteStorage::new(config).expect("open sqlite storage");
    storage.open(schema).expect("open schema");
    crate::test_scratch::Scratched::new(storage, scratch)
}
