import CorpusKit
import CorpusKitProviders
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

extension GLKMigrationCatalog {
    /// Brings every component declaration GeniusLocusKit defines to its current version on `storage`, then
    /// moves a tableless composite row that is behind to its current version; an absent composite row stays
    /// absent. The LocusKit, SynapseKit and CorpusKit declarations are left to those kits' own upgrades.
    package static func upgradeComponents(
        on storage: any Storage, admission: SchemaUpgradeAdmission
    ) async throws {
        let otherKits = Set(CorpusSchemaProfile.attachedComponentDeclarations.map(\.kitID)).union([
            LocusKitSchema.schema.kitID, FactDerivationBindingStore.schemaDeclaration.kitID,
            FactCanonicalValueStore.schemaDeclaration.kitID, VectorStore.schemaDeclaration.kitID,
            VectorRepresentationClaims.schemaDeclaration.kitID, CorpusSchemaProfile.attachedDeclaration.kitID,
            WingLexiconStore.payloadSchemaDeclaration.kitID,
        ])
        for component in GeniusLocusKitSchema.componentDeclarations where !otherKits.contains(component.kitID) {
            try await migrateSchema(of: storage, to: component, admission: admission)
        }
        let composite = GeniusLocusKitSchema.estateSchemaDeclaration
        let stored = try await storage.currentSchemaVersion(for: composite.kitID)
        if stored > 0, stored < composite.version {
            try await migrateSchema(of: storage, to: composite, admission: admission)
        }
    }
}
