// codechi:test zit

use super::*;

#[test]
fn sqlite_cross_kit_drop_per_hop_keeps_the_owners_table_typed() {
    let storage = uncached_sqlite_storage!();
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    storage.open(&SchemaDeclaration::new(DROPPING_KIT, 0, vec![])).expect("kit B records version 0");

    let failed = crate::admitted::sqlite(&storage, &dropping_then_failing_ladder());
    assert!(
        matches!(&failed, Err(StorageError::MigrationFailed { version: 3, reason })
            if reason.contains("no_such_column")),
        "kit B's 2 -> 3 hop must fail at version 3: {failed:?}"
    );
    assert_eq!(
        storage.current_schema_version_for(DROPPING_KIT).unwrap(),
        2,
        "kit B's committed 1 -> 2 hop stays in the ledger"
    );

    assert_seeded_row_reads_typed(&*storage);
}

#[test]
fn sqlite_cross_kit_drop_at_final_site_keeps_the_owners_table_typed() {
    let storage = uncached_sqlite_storage!();
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    insert_seeded_row_as_owner(&*storage);
    storage
        .open(&SchemaDeclaration::new(DROPPING_KIT, 2, vec![]))
        .expect("kit B opens at version 2 with no migration");
    crate::admitted::sqlite(&storage, &dropping_kit_with_historical_drop())
        .expect("kit B reopens with its historical DropTable");
    assert_eq!(
        storage.current_schema_version_for(DROPPING_KIT).unwrap(),
        2,
        "kit B stays at version 2, with no hop run"
    );

    assert_seeded_row_reads_typed(&*storage);
}

#[test]
fn sqlite_own_kit_drop_unregisters_its_table_and_leaves_no_table() {
    let storage = uncached_sqlite_storage!();
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    crate::admitted::sqlite(&storage, &owner_drops_its_table())
        .expect("kit A drops its own table");
    assert_eq!(
        storage.current_schema_version_for(OWNER_KIT).unwrap(),
        2,
        "kit A's ledger reaches version 2"
    );
    assert_table_absent(&*storage, TABLE);
}

#[test]
fn sqlite_drop_and_recreate_keeps_the_table_registered_after_migrate() {
    let storage = uncached_sqlite_storage!();
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    crate::admitted::sqlite(&storage, &owner_drops_and_recreates_its_table())
        .expect("kit A drops and recreates shared_notes");
    assert_eq!(
        storage.current_schema_version_for(OWNER_KIT).unwrap(),
        2,
        "kit A's ledger reaches version 2"
    );

    assert_seeded_row_reads_typed(&*storage);
}

#[test]
fn sqlite_drop_and_recreate_then_later_hop_failure_keeps_the_table_typed() {
    let storage = uncached_sqlite_storage!();
    storage.open(&owner_layout()).expect("kit A opens shared_notes");

    let failed = crate::admitted::sqlite(&storage, &owner_recreates_then_fails());
    assert!(
        matches!(&failed, Err(StorageError::MigrationFailed { version: 3, reason })
            if reason.contains("no_such_column")),
        "the 2 -> 3 hop must fail at version 3: {failed:?}"
    );
    assert_eq!(
        storage.current_schema_version_for(OWNER_KIT).unwrap(),
        2,
        "the ledger stays at the committed version 2"
    );

    assert_seeded_row_reads_typed(&*storage);
}
