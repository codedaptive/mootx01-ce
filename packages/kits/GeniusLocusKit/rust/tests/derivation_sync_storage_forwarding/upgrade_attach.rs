use persistence_kit::Storage;

use super::support::{recording, schema, unopened_recording};

#[test]
fn database_has_user_tables_forwards_the_bases_answer() {
    let (base, wrapper) = unopened_recording();
    assert!(!wrapper.database_has_user_tables().unwrap());
    base.open(&schema()).unwrap();
    assert!(wrapper.database_has_user_tables().unwrap());
    assert_eq!(base.calls(), ["database_has_user_tables", "database_has_user_tables"]);
}

#[test]
fn open_existing_for_upgrade_is_the_bases_registration() {
    let (base, wrapper) = recording();
    wrapper.open_existing_for_upgrade(&schema()).unwrap();
    assert_eq!(base.calls(), ["open_existing_for_upgrade derivation-sync-storage-forwarding"]);
}
