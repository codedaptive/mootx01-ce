// The retiring matrix declaration: one hop that drops the snapshot table.

use persistence_kit::*;

/// The retiring declaration: one hop that drops the snapshot table. The
/// crate's ladder test asserts it ends at its version (PERSISTENCEKIT_SPEC
/// I-7).
pub(crate) fn retired_matrix_schema() -> SchemaDeclaration {
    SchemaDeclaration::new("GeniusLocusKitMatrix", 2, vec![]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropTable { name: "matrix_snapshot".into() }],
    }])
}
