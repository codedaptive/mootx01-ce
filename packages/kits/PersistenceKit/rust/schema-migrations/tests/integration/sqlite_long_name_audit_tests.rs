use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use crate::sqlite_long_name_audit_support::{assert_event, legacy_file, ESTATE, ROW};
use crate::sqlite_support::schema;
use crate::support::ScratchDir;
use persistence_kit::{AuditEvent, BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn exercise(version: u8, migrate: bool) {
    let scratch = ScratchDir::new("long_name_audit");
    let path = scratch.file();
    legacy_file(&path, version);
    let estate = Uuid::parse_str(ESTATE).unwrap();
    let row = Uuid::parse_str(ROW).unwrap();
    let storage = SqliteStorage::new(EstateConfiguration::new(estate,
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 })).unwrap();
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).expect("upgrade legacy audit table");
    if !migrate { storage.open(&schema()).expect("open upgraded audit table"); }
    let audit = storage.audit_log();
    let events = audit.events_for_row(row).expect("read legacy audit rows");
    assert_eq!(events.len(), 2);
    let first = AuditEvent {
        event_id: Uuid::parse_str("00000000-0000-0000-0000-000000000011").unwrap(), estate_uuid: estate, row_id: row,
        hlc: HLC { physical_time: 100, logical_count: 1, node_id: 1 }, verb: "create".into(),
        before_adjective: None, before_operational: None, before_provenance: None,
        after_adjective: 11, after_operational: 12, after_provenance: 13,
        before_lattice_anchor: None, after_lattice_anchor: 14, before_lattice_qid: None,
        after_lattice_qid: if version == 3 { 31 } else { 0 }, actor: "alice".into(), reason: None,
    };
    let second = AuditEvent {
        event_id: Uuid::parse_str("00000000-0000-0000-0000-000000000012").unwrap(), estate_uuid: estate, row_id: row,
        hlc: HLC { physical_time: 200, logical_count: 2, node_id: 2 }, verb: "update".into(),
        before_adjective: Some(21), before_operational: Some(22), before_provenance: Some(23),
        after_adjective: 24, after_operational: 25, after_provenance: 26,
        before_lattice_anchor: Some(27), after_lattice_anchor: 28,
        before_lattice_qid: if version == 3 { Some(32) } else { None },
        after_lattice_qid: if version == 3 { 33 } else { 0 }, actor: "bob".into(),
        reason: if version >= 2 { Some("because".into()) } else { None },
    };
    assert_event(&events[0], &first);
    assert_event(&events[1], &second);
    let appended = AuditEvent {
        event_id: Uuid::parse_str("00000000-0000-0000-0000-000000000013").unwrap(), estate_uuid: estate, row_id: row,
        hlc: HLC { physical_time: 300, logical_count: 3, node_id: 3 }, verb: "append".into(),
        before_adjective: Some(41), before_operational: Some(42), before_provenance: Some(43),
        after_adjective: 44, after_operational: 45, after_provenance: 46,
        before_lattice_anchor: Some(47), after_lattice_anchor: 48, before_lattice_qid: Some(49),
        after_lattice_qid: 50, actor: "carol".into(), reason: Some("new reason".into()),
    };
    audit.append(appended.clone()).expect("append to converted table");
    let events = audit.events_for_row(row).expect("read appended row");
    assert_eq!(events.len(), 3);
    assert_event(&events[0], &first);
    assert_event(&events[1], &second);
    assert_event(&events[2], &appended);
    storage.close().unwrap();
}

macro_rules! cases {
    ($( $name:ident: ($version:expr, $migrate:expr) ),* $(,)?) => {
        $(#[test] fn $name() { exercise($version, $migrate); })*
    };
}
cases! {
    open_v1: (1, false),
    open_v2: (2, false),
    open_v3: (3, false),
    migrate_v1: (1, true),
}
