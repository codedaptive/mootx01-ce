use persistence_kit::schema::SchemaDeclaration;

pub fn historical_migration_schema(historical: SchemaDeclaration) -> SchemaDeclaration {
    SchemaDeclaration::new(historical.kit_id, historical.version, vec![])
}
