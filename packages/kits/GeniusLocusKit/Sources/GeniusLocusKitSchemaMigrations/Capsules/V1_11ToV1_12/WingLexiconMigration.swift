#if GLK_MIGRATION_V1_11_TO_V1_12
import CorpusKitProviders
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Offline 1.11 to 1.12 PPMI schema transition. Historical source text and
/// old provider generations are not copied; the resident builds a wing's
/// first lexicon from its current Locus cohort after the format is admitted.
public enum WingLexiconMigration {
    public enum Error: Swift.Error, Sendable {
        case unsupportedFormat(EstateFormatVersion?)
        case incompleteSchema
    }

    package static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        _ = try requireSchemaUpgradeAdmission(admission)
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if found == .v1_12 { return }
        guard found == .v1_11 else { throw Error.unsupportedFormat(found) }

        let payload = WingLexiconStore.payloadSchemaDeclaration
        try await migrateSchema(of: storage, to: payload, admission: admission)
        try await recordHistoricalComposite(
            GeniusLocusKitSchema.preP11EstateSchemaDeclaration, on: storage, admission: admission)
        guard try await storage.currentSchemaVersion(for: payload.kitID) >= payload.version else {
            throw Error.incompleteSchema
        }
        _ = try await storage.rowStore.count(table: "corpus_wing_lexicon_payload", where: nil)
        try await format.stamp(.v1_12, now: now)
    }
}
#endif
