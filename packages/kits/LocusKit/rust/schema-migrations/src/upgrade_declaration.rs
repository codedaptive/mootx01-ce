use crate::ladder::ladder;
use locus_kit::schema::{schema, SCHEMA_VERSION};
use persistence_kit::schema::SchemaDeclaration;

pub(crate) fn upgrade_declaration(through: i32) -> SchemaDeclaration {
    let mut declaration = schema();
    declaration.version = through;
    if through != SCHEMA_VERSION {
        declaration.indices.clear();
    }
    declaration.migrations = ladder();
    declaration
}
