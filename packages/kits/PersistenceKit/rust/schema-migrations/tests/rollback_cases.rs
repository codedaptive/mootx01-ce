use super::*;

#[test]
fn sqlite_rolled_back_migrate_restores_tables_indices_and_owners() {
    let storage = fresh_storage("pk_s50_restore");
    storage.open(&base_layout()).expect("open the base layout");
    let before = declarations(&storage);
    assert_eq!(before.tables.len(), 2, "precondition: open registers drawers and nodes");
    assert_eq!(before.indices.len(), 1, "precondition: open registers drawers_id_idx");

    let mut migrated = None;
    let mut during = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        migrated = Some(crate::admitted::sqlite(&storage, &grown_layout()));
        during = Some(declarations(&storage));
        Err(deliberate_rollback())
    });
    migrated
        .expect("the block ran")
        .expect("the migrate succeeds inside the level before the rollback");
    assert!(outcome.is_err(), "the block returned Err, so the level must roll back");

    let during = during.expect("the block ran");
    assert_eq!(during.tables.len(), 3, "the migrate added tags");
    assert_eq!(during.indices.len(), 2, "the migrate added drawers_payload_idx");
    assert_eq!(
        during.owners.get("tags").map(String::as_str),
        Some(KIT),
        "the migrate gave tags to Kit"
    );

    assert_restored(&before, &declarations(&storage));
}

#[test]
fn sqlite_rolled_back_drop_table_restores_pruned_table_and_owner() {
    let storage = fresh_storage("pk_s50_drop");
    storage.open(&base_layout()).expect("open the base layout");
    let before = declarations(&storage);
    assert_eq!(before.tables.len(), 2, "precondition: open registers drawers and nodes");
    assert_eq!(
        before.owners.get("nodes").map(String::as_str),
        Some(KIT),
        "precondition: Kit owns nodes"
    );

    let mut migrated = None;
    let mut during = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        migrated = Some(crate::admitted::sqlite(&storage, &dropping_nodes_layout()));
        during = Some(declarations(&storage));
        Err(deliberate_rollback())
    });
    migrated
        .expect("the block ran")
        .expect("the migrate succeeds inside the level before the rollback");
    assert!(outcome.is_err(), "the block returned Err, so the level must roll back");

    let during = during.expect("the block ran");
    assert_eq!(during.tables.len(), 1, "the migrate pruned nodes from the tables");
    assert!(!during.owners.contains_key("nodes"), "the migrate pruned nodes' owner");

    assert_restored(&before, &declarations(&storage));
}
