// codechi:test rit
//! The `estate_uuid` manifest value: valid, absent and corrupt classification, and the first-open audit uuid.
use super::*;

// -----------------------------------------------------------------
// estate_uuid manifest classification — absent vs corrupt vs
// valid. An ABSENT value (fresh estate) is legitimate (node 0, no
// error); a PRESENT-but-malformed value is data corruption and MUST
// fail loud (CorruptStoredValue), never collapse to node 0 / a random
// UUID which would mask the corruption.
// -----------------------------------------------------------------

/// VALID persisted UUID → the correct, stable node id is derived
/// (FNV-1a 32-bit of the raw stored text, masked non-negative), and
/// the estate uuid resolves to that persisted value.
#[test]
fn estate_uuid_valid_persisted_derives_correct_node_id() {
    let stored = "11111111-1111-1111-1111-111111111111";
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let core =
        DrawerStoreCore::open_over(Arc::clone(&storage) as Arc<dyn Storage>, NOW, None, false)
            .unwrap();
    // Overwrite the manifest with a known UUID, then re-open over the
    // same storage so classification runs against the known value.
    core.set_meta("estate_uuid", stored).unwrap();
    let reopened =
        DrawerStoreCore::open_over(storage as Arc<dyn Storage>, NOW + 1, None, false).unwrap();

    // estate uuid resolves to the persisted value (not a fresh mint).
    assert_eq!(reopened.estate_uuid.to_string(), stored);

    // node id is the FNV hash of the raw stored text, masked.
    let expected = (substrate_types::fnv::hash32(stored) & 0x7FFF_FFFF) as i32;
    let state = reopened.classify_estate_uuid().unwrap();
    assert!(matches!(state, EstateUuidState::Present { .. }));
    // The live clock carries that node id.
    assert_eq!(reopened.hlc.lock().unwrap().node_id, expected);
}

/// ABSENT manifest value (fresh estate, key never written) → the
/// legitimate fresh-estate path: classification is `Absent`, and open
/// does NOT error.
#[test]
fn estate_uuid_absent_opens_fresh_no_throw() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let core =
        DrawerStoreCore::open_over(Arc::clone(&storage) as Arc<dyn Storage>, NOW, None, false)
            .unwrap();
    // Delete the estate_uuid row so the value is genuinely absent,
    // simulating an unseeded manifest (the legitimate fresh case).
    let deleted = storage
        .row_store()
        .delete(
            T_MANIFEST,
            &StoragePredicate::Eq(
                Column::new(T_MANIFEST, "key"),
                TypedValue::Text("estate_uuid".to_string()),
            ),
        )
        .unwrap();
    assert_eq!(deleted, 1, "exactly one estate_uuid row removed");

    // Classification reports Absent; no error.
    let state = core.classify_estate_uuid().unwrap();
    assert!(matches!(state, EstateUuidState::Absent));
}

/// PRESENT-but-malformed UUID (data corruption) → fail loud with
/// `CorruptStoredValue { table: "manifest", column: "estate_uuid" }`.
/// NOT node 0, NOT a random UUID, NOT a silent default.
#[test]
fn estate_uuid_corrupt_fails_loud() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let core =
        DrawerStoreCore::open_over(Arc::clone(&storage) as Arc<dyn Storage>, NOW, None, false)
            .unwrap();
    // Corrupt the persisted value in place.
    core.set_meta("estate_uuid", "not-a-uuid").unwrap();

    // classify_estate_uuid fails loud — never a silent fallback.
    let err = core.classify_estate_uuid().unwrap_err();
    match err {
        LocusKitError::CorruptStoredValue {
            ref table,
            ref column,
            ref stored_text,
        } => {
            assert_eq!(table, T_MANIFEST);
            assert_eq!(column, "estate_uuid");
            assert_eq!(stored_text, "not-a-uuid");
        }
        other => panic!("expected CorruptStoredValue, got {:?}", other),
    }

    // And the corruption propagates through the production open path:
    // re-opening over the same corrupt storage must Err, not collapse
    // to node 0 / a random UUID.
    let reopen =
        DrawerStoreCore::open_over(storage as Arc<dyn Storage>, NOW + 1, None, false);
    assert!(
        matches!(
            reopen,
            Err(LocusKitError::CorruptStoredValue { ref column, .. }) if column == "estate_uuid"
        ),
        "open over corrupt estate_uuid must fail loud, got {:?}",
        reopen.map(|_| "Ok"),
    );
}

#[test]
fn first_open_audit_estate_uuid_matches_manifest() {
    // Regression: on a fresh estate the uuid stamped into audit
    // events must equal the manifest estate_uuid.
    let store = open_store();
    let d = sample_drawer("d1", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    let manifest_uuid = Uuid::parse_str(&store.read_manifest().unwrap().estate_uuid).unwrap();
    let row = Uuid::parse_str(&tid("d1")).unwrap();
    let events = store.storage().audit_log().events_for_row(row).unwrap();
    assert!(
        !events.is_empty(),
        "capture must emit a genesis audit event"
    );
    assert_eq!(
        events[0].estate_uuid, manifest_uuid,
        "audit event estate uuid must equal the manifest estate uuid on first open"
    );
}
