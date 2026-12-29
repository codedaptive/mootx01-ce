// codechi:test rit
// revoked_at_read_tests.rs — tests of the grant revocation read rule
// (GENIUSLOCUSKIT_SPEC § grant revocation read): a stored `revoked_at` reads
// through the shared PersistenceKit codec; any present value that does not read
// as a date reads as revoked at `UNREADABLE_REVOCATION_UNIX_SECS`; only NULL or
// absent reads as live.

use std::sync::Arc;
use uuid::Uuid;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use persistence_kit::types::TypedValue;

use super::super::grant::{CustodyMode, Grant, GrantLifetime, GrantScope, ReSharePermission, StoredGrant};
use super::{GrantStore, UNREADABLE_REVOCATION_UNIX_SECS};

/// Insert a well-formed grant row with `revoked_at` set to `value`
/// (omitted when `None`), bypassing `revoke`, and read it back by id.
fn read_back(revoked_at: Option<TypedValue>, issued_at: Option<TypedValue>) -> StoredGrant {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = GrantStore::new(storage.clone()).expect("store init");
    let grant = Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 1.0,
        issued_at: 1_780_272_000.0,
        signature: vec![],
    };
    let mut values = GrantStore::row_from(&grant).expect("row");
    if let Some(v) = revoked_at {
        values.insert("revoked_at".to_string(), v);
    }
    if let Some(v) = issued_at {
        values.insert("issued_at".to_string(), v);
    }
    storage.row_store().upsert("grants", values, &["id".to_string()]).expect("upsert");
    store.get(grant.id).expect("get ok").expect("grant present")
}

#[test]
fn revoked_at_canonical_text_with_milliseconds_reads_as_revoked_at_that_instant() {
    let sg = read_back(Some(TypedValue::Text("2026-06-01T00:00:00.123Z".into())), None);
    assert_eq!(sg.revoked_at, Some(1_780_272_000.123));
}

#[test]
fn revoked_at_whole_second_text_reads_as_revoked_at_that_instant() {
    let sg = read_back(Some(TypedValue::Text("2026-06-01T00:00:00Z".into())), None);
    assert_eq!(sg.revoked_at, Some(1_780_272_000.0));
}

/// SQLite and PostgreSQL return a TIMESTAMP column as epoch milliseconds.
#[test]
fn revoked_at_native_timestamp_is_milliseconds() {
    let sg = read_back(Some(TypedValue::Timestamp(1_780_272_000_123)), None);
    assert_eq!(sg.revoked_at, Some(1_780_272_000.123));
}

#[test]
fn revoked_at_unreadable_value_reads_as_revoked() {
    for value in [
        TypedValue::Text("not-a-date".into()),
        TypedValue::Text(String::new()),
        TypedValue::Text("2026-13-01T00:00:00.000Z".into()),
        TypedValue::Int(1_780_272_000),
        TypedValue::Blob(vec![1]),
    ] {
        let sg = read_back(Some(value.clone()), None);
        assert_eq!(sg.revoked_at, Some(UNREADABLE_REVOCATION_UNIX_SECS),
            "{value:?} must read as revoked, never live");
    }
}

#[test]
fn revoked_at_null_and_absent_read_as_live() {
    assert_eq!(read_back(Some(TypedValue::Null), None).revoked_at, None);
    assert_eq!(read_back(None, None).revoked_at, None);
}

#[test]
fn revoked_at_unreadable_instant_is_the_write_floor() {
    assert_eq!(UNREADABLE_REVOCATION_UNIX_SECS, -62_135_596_800.0);
    assert_eq!(
        persistence_kit::timestamp::format_iso8601((UNREADABLE_REVOCATION_UNIX_SECS * 1000.0) as i64),
        "0001-01-01T00:00:00.000Z"
    );
}

/// A native issued_at (SQLite, PostgreSQL) is epoch milliseconds too.
#[test]
fn revoked_at_issued_at_native_timestamp_is_milliseconds() {
    let sg = read_back(None, Some(TypedValue::Timestamp(1_780_272_000_123)));
    assert_eq!(sg.grant.issued_at, 1_780_272_000.123);
}

/// The text-dict decode follows the same rule: present text, empty or
/// unparseable included, is revoked; absent is live.
#[test]
fn revoked_at_text_dict_decode_fails_closed() {
    let id = Uuid::new_v4().to_string();
    let grantee = Uuid::new_v4().to_string();
    let mut row: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    row.insert("id", &id);
    row.insert("grantee_id", &grantee);
    row.insert("issued_at", "2026-06-01T00:00:00.000Z");
    assert_eq!(GrantStore::decode_row(&row).expect("decode").revoked_at, None);
    for text in ["", "not-a-date"] {
        row.insert("revoked_at", text);
        assert_eq!(GrantStore::decode_row(&row).expect("decode").revoked_at,
            Some(UNREADABLE_REVOCATION_UNIX_SECS), "{text:?}");
    }
    row.insert("revoked_at", "2026-06-01T00:00:00.123Z");
    assert_eq!(GrantStore::decode_row(&row).expect("decode").revoked_at, Some(1_780_272_000.123));
}
