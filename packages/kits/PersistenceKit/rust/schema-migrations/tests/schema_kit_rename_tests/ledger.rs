// codechi:test zit

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{SchemaDeclaration, SchemaKitRenameOutcome, Storage};
use uuid::Uuid;

use super::support::*;

#[test]
fn sqlite_row_moves_with_its_version_and_second_call_is_no_op() {
    let storage = sqlite_storage();
    storage.open(&SchemaDeclaration::new("OldKit", 0, vec![])).unwrap();
    crate::admitted::sqlite(&storage, &ladder("OldKit")).expect("open");
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 3);
    assert_eq!(probe_rows(&*storage), 1);

    let first = storage.rename_schema_kit("OldKit", "NewKit").expect("rename");
    assert_eq!(first, SchemaKitRenameOutcome::Renamed { version: 3 });
    assert_eq!(storage.current_schema_version_for("NewKit").unwrap(), 3);
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 0);

    let second = storage.rename_schema_kit("OldKit", "NewKit").expect("rename again");
    assert_eq!(second, SchemaKitRenameOutcome::NoRow);
    assert_eq!(storage.current_schema_version_for("NewKit").unwrap(), 3);
}

#[test]
fn sqlite_store_opened_under_the_new_id_does_not_replay_its_ladder() {
    let storage = sqlite_storage();
    storage.open(&SchemaDeclaration::new("OldKit", 0, vec![])).unwrap();
    crate::admitted::sqlite(&storage, &ladder("OldKit")).expect("open");
    assert_eq!(probe_rows(&*storage), 1);
    storage.rename_schema_kit("OldKit", "NewKit").expect("rename");

    storage.open(&ladder("NewKit")).expect("open under new id");
    assert_eq!(probe_rows(&*storage), 1);
    assert_eq!(storage.current_schema_version_for("NewKit").unwrap(), 3);

    super::assert_refused_then_seed_row(&storage, &ladder("UnrenamedKit"));
    crate::admitted::sqlite(&storage, &ladder("UnrenamedKit")).expect("open under a third id");
    assert_eq!(probe_rows(&*storage), 2);
}
