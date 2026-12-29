import LocusKit
import PersistenceKit

extension GeniusLocusKitSchema {
    package static func openBackingLayout(on storage: any Storage) async throws {
        let sourceBound = [DerivationStore.schemaDeclaration.kitID, FactDerivationBindingStore.schemaDeclaration.kitID]
        let components = componentDeclarations.filter { !sourceBound.contains($0.kitID) }
        guard try await storage.currentSchemaVersion(for: kitID) != 0 else {
            return try await withSchemaRefusalMapping {
                for component in components { try await storage.open(schema: component) }
                try await storage.open(schema: estateSchemaDeclaration)
            }
        }
        try await openExisting(estateSchemaDeclaration, on: storage)
        for component in components { try await openExisting(component, on: storage) }
    }
}
