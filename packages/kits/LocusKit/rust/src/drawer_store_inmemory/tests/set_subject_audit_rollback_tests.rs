// codechi:test rit
//! setSubject custody: a failed audit append rolls the subject write back.
use super::*;

// -------------------------------------------------------------------
// setSubject custody atomicity
// -------------------------------------------------------------------

/// Atomicity invariant: a forced failure of the custody
/// audit append leaves the subject columns unchanged — the column
/// write and the audit append succeed or fail together.
#[test]
fn set_subject_failed_audit_append_rolls_back_subject_write() {
    let storage = Arc::new(SetSubjectAuditFailingStorage {
        inner: Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
    });
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();

    let id = tid("atomicity-subject");
    let mut d = Drawer::new(
        &id,
        "Content whose subject write must roll back.",
        "test-parent",
        "bilby",
        NOW,
        "test-v1",
    );
    d.udc_code = "001".to_string();
    store.add_drawer(&d, NOW).unwrap();

    let err = store.set_subject_representation(
        &id,
        "Subject that must not persist.",
        "ai-v1",
        NOW + 100,
        "test-actor",
        Some("note that must not persist"),
    );
    assert!(err.is_err(), "injected audit failure must surface as Err");

    // The subject trio must be unchanged (rolled back with the append).
    let after = store.get_drawer(&id).unwrap().unwrap();
    assert!(after.subject.is_none(), "subject column must roll back");
    assert!(after.subject_pipeline_version.is_none());
    assert!(after.subject_at.is_none());

    // And no setSubject custody event may exist.
    let events = store.audit_events_for_row(&id).unwrap();
    assert!(
        events.iter().all(|e| e.verb != "setSubject"),
        "no setSubject custody event may survive the rollback"
    );
}
