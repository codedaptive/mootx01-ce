import GeniusLocusKit
import LocusKit
import PersistenceKit

func openHistoricalLayout(
    _ frozen: SchemaDeclaration, locusVersion: Int, on storage: any Storage
) async throws {
    let locus = LocusKitSchema.schema
    let locusNames = Set(locus.tables.map(\.name))
    try await storage.open(schema: SchemaDeclaration(kitID: locus.kitID, version: locusVersion,
        tables: frozen.tables.filter { locusNames.contains($0.name) }, indices: locus.indices))
    let frozenNames = Set(frozen.tables.map(\.name))
    let derivations = GeniusLocusKitSchema.derivationsV1Declaration
    for component in GeniusLocusKitSchema.componentDeclarations
    where component.kitID != locus.kitID
        && (component.tables.isEmpty || component.tables.contains(where: { frozenNames.contains($0.name) })) {
        try await storage.open(schema: component.kitID == derivations.kitID ? derivations : component)
    }
    try await storage.open(schema: GeniusLocusKitSchema.historicalMigrationDeclaration(frozen))
}
