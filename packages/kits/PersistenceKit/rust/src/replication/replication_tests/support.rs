//! Setup shared by the replication tests: the synthetic schema, storage and audit-event builders.

use crate::audit_log::AuditEvent;
use crate::generated_column::{GeneratedColumn, GeneratedExpression};
use crate::inmemory::InMemoryStorage;
use crate::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use crate::storage::Storage;
use crate::types::ColumnType;
use substrate_types::hlc::HLC;
use uuid::Uuid;

// ── Synthetic schema ─────────────────────────────────────────────────

pub(super) fn synthetic_schema() -> SchemaDeclaration {
    // `items` table: adjective bitmap, blob payload, timestamp, nullable tombstone.
    // Single generated column: state_cluster = adjective_bitmap & 0xF.
    // `events` table: append-only with composite PK and HLC column.
    let items_table = TableDeclaration {
        name: "items".into(),
        columns: vec![
            ColumnDeclaration {
                name: "id".into(),
                column_type: ColumnType::Uuid,
                nullable: false,
                default_value: None,
                role: None,
            },
            ColumnDeclaration {
                name: "adjective_bitmap".into(),
                column_type: ColumnType::Bitmap,
                nullable: false,
                default_value: None,
                role: None,
            },
            ColumnDeclaration {
                name: "payload".into(),
                column_type: ColumnType::Blob,
                nullable: false,
                default_value: None,
                role: None,
            },
            ColumnDeclaration {
                name: "tombstoned_at".into(),
                column_type: ColumnType::Timestamp,
                nullable: true,
                default_value: None,
                role: None,
            },
        ],
        primary_key: vec!["id".into()],
        unique_constraints: vec![],
        // state_cluster = adjective_bitmap & 0xF
        // The replication primitive must NOT write this column; the destination
        // backend recomputes it from adjective_bitmap.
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
            ColumnDeclaration {
                name: "topic_id".into(),
                column_type: ColumnType::Uuid,
                nullable: false,
                default_value: None,
                role: None,
            },
            ColumnDeclaration {
                name: "seq".into(),
                column_type: ColumnType::Int,
                nullable: false,
                default_value: None,
                role: None,
            },
            ColumnDeclaration {
                name: "hlc_stamp".into(),
                column_type: ColumnType::Hlc,
                nullable: false,
                default_value: None,
                role: None,
            },
            ColumnDeclaration {
                name: "content".into(),
                column_type: ColumnType::Text,
                nullable: false,
                default_value: None,
                role: None,
            },
        ],
        primary_key: vec!["topic_id".into(), "seq".into()],
        unique_constraints: vec![],
        generated_columns: vec![],
        append_only: true,
        hashable: false,
    };

    SchemaDeclaration {
        kit_id: "RustReplicationTestKit".into(),
        version: 1,
        tables: vec![items_table, events_table],
        indices: vec![],
        migrations: vec![],
    }
}

pub(super) fn make_storage(schema: &SchemaDeclaration) -> InMemoryStorage {
    let estate_id = Uuid::new_v4();
    let storage = InMemoryStorage::with_estate(estate_id);
    storage.open(schema).expect("open failed");
    storage
}

pub(super) fn make_audit_event(estate_id: Uuid, row_id: Uuid, physical_time: i64) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: estate_id,
        row_id,
        hlc: HLC::new(physical_time, 0, 1),
        verb: "capture".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0,
        after_operational: 0,
        after_provenance: 0,
        before_lattice_anchor: None,
        after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0,
        actor: "test".into(),
        reason: None,
    }
}
