import PersistenceKit

extension SQLiteBackend {
    package func declaredTablePresent(_ schema: SchemaDeclaration) throws -> Bool {
        try schema.tables.contains(where: { try mainHasBaseTable($0.name) })
    }
}
