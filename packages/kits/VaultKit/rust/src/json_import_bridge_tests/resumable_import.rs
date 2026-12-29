// codechi:test rit
//! Resumable import: re-sending a seed writes only what is missing.

use super::support::*;
use crate::error::VaultKitError;

// MARK: - Resumable import
//
// Re-sending a seed whose earlier import stopped part way writes only what
// is missing; a record whose lineage is present with different content is
// refused before any write.

#[test]
fn half_a_seed_then_the_whole_seed_resumes() {
    let (coordinator, handle) = open_estate();
    let half = import_json(&coordinator, &handle, &resume_seed_json(4, &[])).expect("half");
    assert_eq!(half.drawers_written, 4);
    assert_eq!(half.drawers_already_present, 0);

    let whole = import_json(&coordinator, &handle, &resume_seed_json(10, &[])).expect("whole");
    assert_eq!(whole.drawers_written, 6);
    assert_eq!(whole.drawers_already_present, 4);
    assert_eq!(whole.facts_already_present, 4);
    assert_eq!(whole.facts_written, 6);
    // Tunnels: r0->r1, r1->r2, r2->r3 exist; r3->r4 has a present source
    // and a new target so it is created; r4->r5 .. r8->r9 are new.
    assert_eq!(whole.tunnels_already_present, 3);
    assert_eq!(whole.tunnels_created, 6);
    // The id map covers written and present records alike.
    assert_eq!(whole.drawer_id_by_record_id.len(), 10);
    assert_eq!(whole.drawer_id_by_record_id["r0"], half.drawer_id_by_record_id["r0"]);

    assert_eq!(resume_counts(&coordinator, &handle), (10, 10, 9));
}

#[test]
fn re_sending_a_completed_seed_writes_nothing() {
    let (coordinator, handle) = open_estate();
    let first = import_json(&coordinator, &handle, &resume_seed_json(5, &[])).expect("first");
    let again = import_json(&coordinator, &handle, &resume_seed_json(5, &[])).expect("again");
    assert_eq!(again.drawers_written, 0);
    assert_eq!(again.drawers_already_present, 5);
    assert_eq!((again.facts_written, again.facts_already_present), (0, 5));
    assert_eq!((again.tunnels_created, again.tunnels_already_present), (0, 4));
    assert_eq!(again.drawer_id_by_record_id, first.drawer_id_by_record_id);
    assert_eq!(resume_counts(&coordinator, &handle), (5, 5, 4));
}

#[test]
fn a_record_changed_between_the_two_calls_is_refused_before_any_write() {
    let changes = [
        ("content", resume_record(2, Some("someone edited this seed"), "rm", "prose", None)),
        ("room", resume_record(2, None, "other-room", "prose", None)),
        ("kind", resume_record(2, None, "rm", "code", None)),
    ];
    for (field, json) in changes {
        let (coordinator, handle) = open_estate();
        import_json(&coordinator, &handle, &resume_seed_json(4, &[])).expect("first");
        let before = resume_counts(&coordinator, &handle);
        let outcome = import_json(&coordinator, &handle, &resume_seed_json(10, &[(2, json)]));
        match outcome {
            Err(VaultKitError::AdapterError(message)) => {
                assert!(message.contains("record[2]") && message.contains("\"r2\""), "{message}");
                assert!(message.contains("lineage collision"), "{message}");
                assert!(message.contains(&format!("different {field}")), "{message}");
            }
            other => panic!("expected a refusal for the changed {field}; got {other:?}"),
        }
        // ZERO writes: the estate is exactly what the first call left.
        assert_eq!(resume_counts(&coordinator, &handle), before, "{field}: the refusal wrote something");
    }
}

#[test]
fn a_withdrawn_stored_row_is_refused_never_skipped_as_present() {
    let (coordinator, handle) = open_estate();
    let first = import_json(&coordinator, &handle, &resume_seed_json(3, &[])).expect("first");
    coordinator
        .lock()
        .unwrap()
        .withdraw(&handle, &first.drawer_id_by_record_id["r1"], Some("test-withdrawal"), NOW)
        .expect("withdraw");
    match import_json(&coordinator, &handle, &resume_seed_json(6, &[])) {
        Err(VaultKitError::AdapterError(message)) => assert!(message.contains("record[1]"), "{message}"),
        other => panic!("expected a refusal for the withdrawn record; got {other:?}"),
    }
    assert_eq!(coordinator.lock().unwrap().count_drawer_rows(&handle).expect("count"), 3);
}

#[test]
fn resume_fills_a_subject_the_earlier_run_never_wrote() {
    let (coordinator, handle) = open_estate();
    import_json(&coordinator, &handle, &resume_seed_json(2, &[])).expect("first");
    let with_subject = resume_record(1, None, "rm", "prose", Some("seed subject for record one"));
    let report = import_json(&coordinator, &handle, &resume_seed_json(2, &[(1, with_subject)]))
        .expect("resume");
    assert_eq!(report.drawers_written, 0);
    assert_eq!(report.subjects_provided, 1);
    assert_eq!(report.subjects_debt, 1);
    let drawer_id = report.drawer_id_by_record_id["r1"].clone();
    let stored = coordinator
        .lock()
        .unwrap()
        .estate_for(&handle)
        .expect("estate")
        .drawer_by_id(&drawer_id)
        .expect("read")
        .expect("drawer present");
    assert_eq!(stored.subject.as_deref(), Some("seed subject for record one"));

    let other = resume_record(1, None, "rm", "prose", Some("a different subject"));
    match import_json(&coordinator, &handle, &resume_seed_json(2, &[(1, other)])) {
        Err(VaultKitError::AdapterError(message)) => {
            assert!(message.contains("different subject"), "{message}")
        }
        other => panic!("expected a refusal for the changed subject; got {other:?}"),
    }
}

#[test]
fn the_receipt_carries_the_already_present_counts() {
    let (coordinator, handle) = open_estate();
    import_json(&coordinator, &handle, &resume_seed_json(2, &[])).expect("first");
    import_json(&coordinator, &handle, &resume_seed_json(3, &[])).expect("second");
    let receipts: Vec<_> = coordinator
        .lock()
        .unwrap()
        .recall_diary_entries(&handle)
        .expect("diary")
        .into_iter()
        .filter(|e| e.agent_name == crate::vault_bridge::VaultBridge::RECEIPT_AGENT_NAME)
        .collect();
    let last = receipts
        .iter()
        .find(|e| e.entry.contains("\"drawersAlreadyPresent\":2"))
        .expect("the resumed run's receipt");
    assert!(last.entry.contains("\"drawersWritten\":1"));
    assert!(last.entry.contains("\"factsAlreadyPresent\":2"));
    assert!(last.entry.contains("\"tunnelsAlreadyPresent\":1"));
}
