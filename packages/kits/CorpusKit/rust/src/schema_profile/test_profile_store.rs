// test_profile_store.rs: a store holding the standalone operating profile, for this crate's unit tests.

use super::{standalone_component_declarations, standalone_declaration};
use persistence_kit::{SchemaDeclaration, Storage};

/// Create the standalone profile: each component in order, then the passage ranges when the
/// build has them and `passage_indexing` is on, then the profile.
pub(crate) fn migrate_standalone_profile(storage: &dyn Storage, passage_indexing: bool) {
    migrate_each(storage, standalone_component_declarations());
    if passage_indexing {
        #[cfg(feature = "standalone-passages")]
        migrate_each(storage, vec![crate::passages_store::CorpusPassagesStore::schema_declaration()]);
    }
    migrate_each(storage, vec![standalone_declaration()]);
}

fn migrate_each(storage: &dyn Storage, declarations: Vec<SchemaDeclaration>) {
    for declaration in declarations {
        storage
            .migrate(&declaration)
            .unwrap_or_else(|e| panic!("migrate {}: {e:?}", declaration.kit_id));
    }
}
