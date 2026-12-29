// codechi:test zit

use super::*;
use super::ladders::{
    dropping_kit_with_historical_drop, dropping_then_failing_ladder, owner_drops_and_recreates_its_table,
    owner_drops_its_table, owner_layout, owner_recreates_then_fails,
};
use super::support::{fresh_storage, owner_state, registered, Registered, DROPPING_KIT};

#[test]
fn per_hop_drop_by_another_kit_keeps_the_owners_declaration_and_owner() {
    let storage = fresh_storage("pk_drop_owner_wb_hop");
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    storage.open(&SchemaDeclaration::new(DROPPING_KIT, 0, vec![])).expect("kit B records version 0");

    let failed = crate::admitted::sqlite(&storage, &dropping_then_failing_ladder());
    assert!(
        matches!(&failed, Err(StorageError::MigrationFailed { version: 3, reason })
            if reason.contains("no_such_column")),
        "kit B's 2 -> 3 hop must fail at version 3: {failed:?}"
    );

    assert_eq!(
        registered(&storage),
        owner_state(),
        "kit B's committed DropTable must leave kit A's declaration and owner in place"
    );
}

#[test]
fn final_site_drop_by_another_kit_keeps_the_owners_declaration_and_owner() {
    let storage = fresh_storage("pk_drop_owner_wb_final");
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    storage
        .open(&SchemaDeclaration::new(DROPPING_KIT, 2, vec![]))
        .expect("kit B opens at version 2 with no migration");
    crate::admitted::sqlite(&storage, &dropping_kit_with_historical_drop())
        .expect("kit B reopens with its historical DropTable");

    assert_eq!(
        registered(&storage),
        owner_state(),
        "the end-of-apply prune must leave kit A's declaration and owner in place"
    );
}

#[test]
fn own_kit_drop_removes_its_declaration_and_owner() {
    let storage = fresh_storage("pk_drop_owner_wb_own");
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    crate::admitted::sqlite(&storage, &owner_drops_its_table())
        .expect("kit A drops its own table");

    assert_eq!(
        registered(&storage),
        Registered { tables: vec![], owners: BTreeMap::new() },
        "a DropTable by the owning kit must remove its declaration and owner"
    );
}

#[test]
fn drop_and_recreate_keeps_declaration_and_owner_after_migrate() {
    let storage = fresh_storage("pk_drop_owner_wb_recreate");
    storage.open(&owner_layout()).expect("kit A opens shared_notes");
    crate::admitted::sqlite(&storage, &owner_drops_and_recreates_its_table())
        .expect("kit A drops and recreates shared_notes");

    assert_eq!(
        registered(&storage),
        owner_state(),
        "a re-declared table must stay registered and owned after the final prune"
    );
}

#[test]
fn drop_and_recreate_then_later_hop_failure_keeps_declaration_and_owner() {
    let storage = fresh_storage("pk_drop_owner_wb_recreate_fail");
    storage.open(&owner_layout()).expect("kit A opens shared_notes");

    let failed = crate::admitted::sqlite(&storage, &owner_recreates_then_fails());
    assert!(
        matches!(&failed, Err(StorageError::MigrationFailed { version: 3, reason })
            if reason.contains("no_such_column")),
        "the 2 -> 3 hop must fail at version 3: {failed:?}"
    );

    assert_eq!(
        registered(&storage),
        owner_state(),
        "the committed 1 -> 2 hop must keep the re-declared table registered and owned"
    );
}
