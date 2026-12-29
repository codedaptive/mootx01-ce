//! The shared table_exists assertions every backend runs.

use persistence_kit::error::StorageError;
use persistence_kit::schema::{Migration, SchemaDeclaration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// Shared case bodies, run against any backend
// ─────────────────────────────────────────────────────────────────

/// A table that a kit declares and opens is present.
pub(super) fn assert_declared_table_is_present(storage: &dyn Storage) {
    storage.open(&schema(1, vec![table("t")])).expect("the declaration opens");
    assert_eq!(storage.table_exists("t"), Ok(true), "a declared, opened table is present");
}

/// A name that no table holds is absent from a freshly opened store.
pub(super) fn assert_absent_name_is_absent(storage: &dyn Storage) {
    storage.open(&schema(1, vec![table("t")])).expect("the declaration opens");
    assert_eq!(storage.table_exists("nope"), Ok(false), "a name no table holds is absent");
}

/// A table that a later hop drops is present before the hop and absent after it.
/// The first assertion is the positive control.
pub(super) fn assert_table_dropped_by_own_hop_is_absent<S: Storage>(storage: &S, migrate: fn(&S, &SchemaDeclaration) -> persistence_kit::StorageResult<()>) {
    storage.open(&schema(1, vec![table("t")])).expect("the declaration opens");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: t is present before the drop");
    let drop_t = SchemaDeclaration::new(KIT, 2, vec![]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropTable { name: "t".to_string() }],
    }]);
    migrate(storage, &drop_t).expect("the v2 hop drops t");
    assert_eq!(storage.table_exists("t"), Ok(false), "a dropped table is absent");
}

/// A name that is not a plain identifier is refused by name.
pub(super) fn assert_invalid_identifiers_are_refused(storage: &dyn Storage) {
    for &name in &["a.b", "", "x;--"] {
        assert_eq!(
            storage.table_exists(name),
            Err(StorageError::InvalidIdentifier { name: name.to_string() }),
            "table_exists must refuse {name:?} by name"
        );
    }
}
