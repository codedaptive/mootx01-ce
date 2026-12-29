use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use persistence_kit::pg_test_support as common;
use common::TestDatabase;
use persistence_kit::{AuditEvent, Storage};
use substrate_types::hlc::HLC;
use uuid::Uuid;
use super::support::*;
use super::support_packed::*;

#[test]
fn audit_layout_ladder_converts_a_packed_layout_table_keeping_its_rows() {
    let Some(db) = TestDatabase::from_env("audit_layout_ladder_converts_a_packed_layout_table_keeping_its_rows") else {
        return;
    };
    let event = legacy_event();
    let mut admin = raw(&db);
    make_packed_layout(&mut admin,&event);
    let s = storage(&db);
    upgrade_storage_layout(&s, Some(&mint_schema_upgrade_admission())).expect("the ladder converts the table");
    assert_eq!(s.current_schema_version_for(AUDIT_LAYOUT_KIT_ID).unwrap(), 1);

    let columns = audit_columns(&mut admin);
    let names: Vec<&str> = columns.iter().map(|(n, _)| n.as_str()).collect();
    for expected in [
        "event_id", "hlc", "physical_time", "logical_count", "node_id", "estate_uuid", "row_id", "verb",
        "before_adjective", "before_operational", "before_provenance", "after_adjective",
        "after_operational", "after_provenance", "before_lattice_anchor", "after_lattice_anchor",
        "before_lattice_qid", "after_lattice_qid", "actor", "reason",
    ] {
        assert!(names.contains(&expected), "converted table lacks {expected}: {names:?}");
    }
    assert_eq!(names.len(), 20, "no column left over from the packed layout: {names:?}");
    for id in ["event_id", "estate_uuid", "row_id"] {
        let ty = &columns.iter().find(|(n, _)| n == id).unwrap().1;
        assert_eq!(ty, "text", "{id} is TEXT after the conversion");
    }
    assert_eq!(
        audit_indexes(&mut admin),
        vec!["_storagekit_audit_chrono", "_storagekit_audit_pkey", "_storagekit_audit_row_chrono"],
    );
    let fresh = TestDatabase::create(&common::pg_base_url("fresh layout").expect("base url"));
    let f = storage(&fresh);
    f.open(&schema()).expect("open a fresh estate");
    f.close().unwrap();
    let mut fresh_admin = raw(&fresh);
    assert_eq!(audit_column_definitions(&mut admin), audit_column_definitions(&mut fresh_admin));
    assert_eq!(audit_index_definitions(&mut admin), audit_index_definitions(&mut fresh_admin));

    s.open(&schema()).expect("the converted estate opens");
    let events = s.audit_log().events_for_row(event.row_id).unwrap();
    assert_eq!(fields(&events), fields(std::slice::from_ref(&event)), "the converted row reads back field for field");

    let later = AuditEvent {
        event_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_000_000_000_124, logical_count: 0, node_id: 1 },
        actor: "converted-layout-row".into(),
        reason: None,
        ..event.clone()
    };
    s.audit_log().append(later.clone()).unwrap();
    assert_eq!(fields(&s.audit_log().iterate(Some(event.hlc), None, 10).unwrap()), fields(std::slice::from_ref(&later)));
    assert_eq!(fields(&s.audit_log().events_for_row(event.row_id).unwrap()), fields(&[event, later]));
    s.close().unwrap();
}

#[test]
fn audit_layout_ladder_converts_a_table_without_reason() {
    let Some(db) = TestDatabase::from_env("audit_layout_ladder_converts_a_table_without_reason") else {
        return;
    };
    let event = AuditEvent { reason: None, ..legacy_event() };
    let mut admin = raw(&db);
    make_packed_layout_with(&mut admin, &event, false);
    let s = storage(&db);
    upgrade_storage_layout(&s, Some(&mint_schema_upgrade_admission())).expect("the ladder converts the table");
    assert!(
        audit_columns(&mut admin).contains(&("reason".to_string(), "text".to_string())),
        "the hop itself adds reason, before any other open"
    );
    s.open(&schema()).expect("the converted estate opens");
    assert_eq!(fields(&s.audit_log().events_for_row(event.row_id).unwrap()), fields(&[event]));
    s.close().unwrap();
}

#[test]
fn audit_layout_ladder_is_a_no_op_on_the_current_layout() {
    let Some(db) = TestDatabase::from_env("audit_layout_ladder_is_a_no_op_on_the_current_layout") else {
        return;
    };
    let mut admin = raw(&db);
    let s = storage(&db);
    s.open(&schema()).unwrap();
    let event =AuditEvent { actor: "rust".into(), ..legacy_event() };
    s.audit_log().append(event.clone()).unwrap();
    let columns = audit_columns(&mut admin);
    crate::admitted::pg(&s, &audit_layout_ladder()).expect("ladder on the current layout");
    crate::admitted::pg(&s, &audit_layout_ladder()).expect("ladder again");
    assert_eq!(s.current_schema_version_for(AUDIT_LAYOUT_KIT_ID).unwrap(), 1);
    assert_eq!(audit_columns(&mut admin), columns);
    assert_eq!(fields(&s.audit_log().events_for_row(event.row_id).unwrap()), fields(&[event]));
    s.close().unwrap();
}
