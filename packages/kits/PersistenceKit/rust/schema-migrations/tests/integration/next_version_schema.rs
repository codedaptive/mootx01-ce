use crate::with_indices_dropped_support::schema;
use persistence_kit::{Migration, SchemaDeclaration};

pub(crate) fn next_version_schema() -> SchemaDeclaration {
    let mut declaration = schema().with_migrations(vec![Migration { from_version: 1, to_version: 2, operations: vec![] }]);
    declaration.version = 2;
    declaration
}
