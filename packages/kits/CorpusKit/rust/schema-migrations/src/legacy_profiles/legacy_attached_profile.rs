// legacy_attached_profile.rs: `legacy_attached_profile`, the attached profile as one table-carrying declaration.

use crate::split_components::{
    split_attached_components, split_basis_meta_table, split_shared_rows_retained_index,
};
use persistence_kit::{Migration, SchemaDeclaration, SchemaOperation};

/// The attached profile at version 17 with the tables and indices of every component as they are
/// at the split, and the hops that add the shared-rows index and the basis meta table.
pub fn legacy_attached_profile() -> SchemaDeclaration {
    let components = split_attached_components();
    let tables = components.iter().flat_map(|c| c.tables.clone()).collect();
    let indices = components.into_iter().flat_map(|c| c.indices).collect();
    SchemaDeclaration::new("CorpusKitAttached", 17, tables)
        .with_indices(indices)
        .with_migrations(vec![
            Migration {
                from_version: 15,
                to_version: 16,
                operations: vec![SchemaOperation::AddIndex(split_shared_rows_retained_index())],
            },
            Migration {
                from_version: 16,
                to_version: 17,
                operations: vec![SchemaOperation::CreateTable(split_basis_meta_table())],
            },
        ])
}
