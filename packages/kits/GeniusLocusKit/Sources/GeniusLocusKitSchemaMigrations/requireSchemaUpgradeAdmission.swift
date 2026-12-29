import PersistenceKitSchemaMigrations

func requireSchemaUpgradeAdmission(_ admission: SchemaUpgradeAdmission?) throws -> SchemaUpgradeAdmission {
    guard let admission else { throw SchemaUpgradeNotAdmitted() }
    return admission
}
