use super::{
    is_concurrent_schema_creation, SqlState, ARCHIVE_MANIFEST_TABLE_NAME, ARCHIVE_SCHEMA_NAME,
    ESTATE_OPEN_LOCK_KEY, ESTATE_SCHEMA_NAME,
};

#[test]
fn estate_and_archive_schema_names_are_fixed() {
    assert_eq!(ESTATE_SCHEMA_NAME, "moot");
    assert_eq!(ARCHIVE_SCHEMA_NAME, "moot_archive");
    assert_eq!(ARCHIVE_MANIFEST_TABLE_NAME, "_moot_archive_manifest");
}

#[test]
fn concurrent_schema_creation_tolerates_only_23505_and_42p06() {
    assert!(is_concurrent_schema_creation(Some(&SqlState::from_code("23505"))));
    assert!(is_concurrent_schema_creation(Some(&SqlState::from_code("42P06"))));
    assert!(!is_concurrent_schema_creation(Some(&SqlState::from_code("42501"))));
    assert!(!is_concurrent_schema_creation(None));
}

#[test]
fn estate_open_lock_key_is_the_shared_mootopen_key() {
    assert_eq!(ESTATE_OPEN_LOCK_KEY, 0x6D6F6F746F70656E);
    assert_eq!(&ESTATE_OPEN_LOCK_KEY.to_be_bytes(), b"mootopen");
}
