// legacy_standalone_profile.rs: `legacy_standalone_profile`, the standalone profile as one table-carrying declaration.

use crate::split_components::{
    split_basis_meta_table, split_shared_rows_retained_index, split_standalone_components,
};
use persistence_kit::{Migration, SchemaDeclaration, SchemaOperation};

/// The standalone profile with the tables and indices of every component as they are at the
/// split, plus the passage ranges when `passage_indexing` is on, and the hops that add the
/// shared-rows index and the basis meta table. A `standalone-passages` build also holds the
/// index configuration, whose version makes each stamp one higher: 21, against 20 without it.
pub fn legacy_standalone_profile(passage_indexing: bool) -> SchemaDeclaration {
    #[cfg(not(feature = "standalone-passages"))]
    assert!(!passage_indexing, "standalone passage indexing is not compiled in this build");
    #[allow(unused_mut)] // mutable only in the standalone-passages build
    let mut components = split_standalone_components();
    #[cfg(feature = "standalone-passages")]
    if passage_indexing {
        components.push(crate::split_components::split_passages_component());
    }
    let tables = components.iter().flat_map(|c| c.tables.clone()).collect();
    let indices = components.into_iter().flat_map(|c| c.indices).collect();
    let version = if cfg!(feature = "standalone-passages") { 21 } else { 20 };
    let add_index = || SchemaOperation::AddIndex(split_shared_rows_retained_index());
    // The second hop is the sync-state stamp. It carries the index too: a store can be recorded
    // at that hop's start version without it, and the operation skips an index that exists.
    let add_meta_table = SchemaOperation::CreateTable(split_basis_meta_table());
    let migrations = [add_index(), add_index(), add_meta_table]
        .into_iter()
        .zip(version - 3..)
        .map(|(operation, from_version)| Migration {
            from_version,
            to_version: from_version + 1,
            operations: vec![operation],
        })
        .collect();
    SchemaDeclaration::new("CorpusKitStandalone", version, tables)
        .with_indices(indices)
        .with_migrations(migrations)
}
