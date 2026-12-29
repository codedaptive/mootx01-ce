use super::{component_schemas, composite_schema};
use persistence_kit::schema::SchemaDeclaration;

pub fn replication_schema() -> SchemaDeclaration {
    let mut schema = composite_schema();
    for component in component_schemas() {
        schema.tables.extend(component.tables);
        schema.indices.extend(component.indices);
    }
    schema
}
