//! Shared setup for the SQLite conformance suite: the stores each section opens and the audit event.

use crate::common;
use common::{ScratchDir, Scratched};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;
use persistence_kit::AuditEvent;
use substrate_types::hlc::HLC;
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

pub(super) fn make_sqlite_audit_storage() -> Scratched<SqliteStorage> {
    let scratch = ScratchDir::new("pk_audit_reason");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite storage");
    let schema = persistence_kit::SchemaDeclaration::new("reason-test", 1, vec![]);
    storage.open(&schema).expect("open schema");
    Scratched::new(storage, scratch)
}

pub(super) fn make_sqlite_introspect() -> Scratched<SqliteStorage> {
    let scratch = ScratchDir::new("pk_introspect");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite storage");
    let schema = SchemaDeclaration::new(
        "introspect-test",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("label"),
            ],
            vec!["id".into()],
        )],
    );
    storage.open(&schema).expect("open schema");
    Scratched::new(storage, scratch)
}

pub(super) fn chrono_event(row_id: Uuid, hlc: HLC, verb: &str) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id,
        hlc,
        verb: verb.into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 1,
        after_operational: 2,
        after_provenance: 3,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "chrono-test".into(),
        reason: None,
    }
}

pub(super) fn make_sqlite_nesting_storage() -> Scratched<SqliteStorage> {
    let scratch = ScratchDir::new("pk_nesting");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite storage");
    let schema = persistence_kit::SchemaDeclaration::new("nesting-test", 1, vec![]);
    storage.open(&schema).expect("open schema");
    Scratched::new(storage, scratch)
}
