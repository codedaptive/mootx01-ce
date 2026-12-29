// codechi:test rit
use super::*;

#[test]
fn pending_refresh_succeeds_without_writing_a_manifest() {
    let scratch = crate::test_support::ScratchDir::new("pending-refresh");
    let record = registered_sqlite(&scratch, "pending");
    std::fs::write(record.database_path(), b"SQLite format 3\0 and a body").unwrap();
    std::fs::write(record.directory.join(persistence_kit::INSTALL_KEY_FILE), [42u8; 32]).unwrap();
    refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed,
        || panic!("pending encryption already has a key")).unwrap();
    assert!(!record.manifest_path().exists());
}
