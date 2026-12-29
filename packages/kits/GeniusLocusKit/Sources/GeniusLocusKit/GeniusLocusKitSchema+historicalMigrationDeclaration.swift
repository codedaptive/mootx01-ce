import PersistenceKit

extension GeniusLocusKitSchema {
    /// The declaration an old GLK capsule migrates kit `GeniusLocusKit` to: the
    /// frozen composite's kit ID and version only. The composite owns no
    /// tables, so a capsule installs its tables through their owners'
    /// declarations.
    public static func historicalMigrationDeclaration(_ historical: SchemaDeclaration) -> SchemaDeclaration {
        SchemaDeclaration(kitID: historical.kitID, version: historical.version, tables: [])
    }
}
