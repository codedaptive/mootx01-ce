#if GLK_MIGRATION_V1_14_TO_V1_15
import Foundation
import GeniusLocusKit
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Offline 1.14→1.15: LocusKit schema v22, `kg_facts.template_bitmap`
/// (ADR-037). Climbs LocusKit to v22 through LocusKit's own routine; the
/// v21 → v22 hop adds the column at 0 on every existing fact, and no fact is
/// rewritten. A store below v21, format 1.14's LocusKit layout, is refused
/// unchanged, and one already past v22 is left where it is. Re-stamps the
/// composite schema at the frozen 1.15 composite
/// (`preQualityRankEstateSchemaDeclaration`), so the Locus and derivation
/// tables keep their owners' layouts. Stamps 1.15 last, so an interrupted run
/// retries the same idempotent steps.
public enum TemplateMaskMigration {
    public enum Error: Swift.Error, Sendable {
        case unsupportedFormat(EstateFormatVersion?)
    }

    package static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws {
        _ = try requireSchemaUpgradeAdmission(admission)
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if found == .v1_15 { return }
        guard found == .v1_14 else { throw Error.unsupportedFormat(found) }
        guard try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) >= 21 else {
            throw Error.unsupportedFormat(found)
        }
        _ = try await upgradeLocusKitSchema(storage: storage, admission: admission,
            resolveForeignKey: UnreachableForeignKeyResolver(), through: 22)
        try await recordHistoricalComposite(
            GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration, on: storage, admission: admission)
        try await format.stamp(.v1_15, now: now)
    }
}
#endif
