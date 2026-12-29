import PersistenceKit

extension GeniusLocusKitSchema {
    /// The table list `StorageReplicator` copies: the union of
    /// `componentDeclarations` under the composite kit ID and version. No store
    /// opens it, with `open(schema:)` or `openExisting(schema:)`: an estate opens
    /// each component declaration and `estateSchemaDeclaration`
    /// (`openEstateLayout(on:)`).
    package static var replicationDeclaration: SchemaDeclaration {
        let components = componentDeclarations
        return SchemaDeclaration(kitID: kitID, version: version,
            tables: components.flatMap(\.tables), indices: components.flatMap(\.indices))
    }
}
