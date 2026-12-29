// ReopenDeclaredTablesTests.swift
// Reopen gates for preferences, post-prepare passes, every kind's declared tables and the 1.13 capsule.

import Foundation
import Testing
import FactExtractionKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport

@Suite("Reopen: preferences, post-prepare passes and every kind read declared tables", .scratchDirectory)
struct ReopenDeclaredTablesTests {

    @Test("a reopened estate's preferences read their stored values, not defaults")
    func preferencesReadStoredValues() async throws {
        let url = estateURL("prefs")
        let estateID = UUID()
        try await provisionAndClose(.glk, at: url, estateID: estateID) { kit, handle in
            try await kit.provisionPreference(.consolidation, .off, for: handle, now: reopenNow)
        }

        let direct = try reopened(url, estateID: estateID)
        #expect(try await EstatePreferenceTable(storage: direct).setting("consolidation") == "off")
        #expect(direct.ledger.refused.isEmpty, "refused: \(direct.ledger.refused)")
        await direct.close()

        let storage = try reopened(url, estateID: estateID)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: reopenOwner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: reopenNow)
        #expect(try await kit.provisionedPreference(.consolidation, for: handle) == .off,
                "the stored off, not the default on")
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        try await kit.close(handle)
    }

    @Test("after prepare on a reopened current estate the post-prepare passes run without a refusal")
    func postPreparePassesReadDeclaredTables() async throws {
        let url = estateURL("prepare")
        let estateID = UUID()
        try await provisionAndClose(.glk, at: url, estateID: estateID)

        let storage = try reopened(url, estateID: estateID)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: reopenOwner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: reopenNow)
        let preparation = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: reopenNow)
        #expect(preparation.format == .current)
        _ = try await DerivationQualityRankBackfill.run(storage: storage)
        _ = try await DerivationOutcomeSpellingBackfill.run(storage: storage)
        _ = try await CanonicalPayloadConvergence.run(storage: storage)
        // The templates-v4 library FactExtractionKit's conformance vector shares.
        let templates = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("FactExtractionKit/Tests/Conformance/template_projection_v2_templates")
        _ = try await TemplateFactReprojection.run(
            storage: storage, library: try FactTemplateLibrary(directory: templates, digest: "template-projection-v2"))
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        try await kit.close(handle)
    }

    @Test("a reopened LocusOnly or CorpusOnly estate declares every GLK-owned source-store table on open",
          arguments: [EstateKind.locusOnly, EstateKind.corpusOnly])
    func otherKindsDeclareSourceTables(kind: EstateKind) async throws {
        let url = estateURL("kind-\(kind.rawValue)")
        let estateID = UUID()
        try await provisionAndClose(kind, at: url, estateID: estateID)

        let storage = try reopened(url, estateID: estateID)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: reopenOwner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: reopenNow)
        try await kit.wireSubstores(for: handle, kind: kind, backingStorage: storage, now: reopenNow)
        for table in ["model_provider_registrations", "derivation_work_claims", "derivation_results",
                      "derivation_result_parts", "derivation_acceptance", "fact_derivation_bindings",
                      "corpus_wing_lexicon_payload", "kg_fact_canonical_values", "estate_preferences"] {
            #expect(storage.ledger.isDeclared(table), "\(table) is not declared after a \(kind.rawValue) reopen")
            _ = try await storage.rowStore.count(table: table, where: nil)
        }
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        try await kit.close(handle)
    }

    @Test("open alone declares the format and derivation tables LocusKit reads on the source storage, every kind",
          arguments: [EstateKind.glk, EstateKind.locusOnly, EstateKind.corpusOnly])
    func openDeclaresTheTablesLocusKitReads(kind: EstateKind) async throws {
        let url = estateURL("locus-reads-\(kind.rawValue)")
        let estateID = UUID()
        try await provisionAndClose(kind, at: url, estateID: estateID)

        // GLK's acceptance source reads `glk_estate_format` and
        // `derivation_acceptance` for LocusKit's fact readers, through the
        // same storage (FactDerivationBindingStore), and cannot declare them,
        // so the storage GLK hands LocusKit has them declared once open
        // returns, before any wiring or stamp read.
        let storage = try reopened(url, estateID: estateID)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: reopenOwner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: reopenNow)
        for table in ["glk_estate_format", "derivation_acceptance"] {
            #expect(storage.ledger.isDeclared(table), "\(table) is not declared after a \(kind.rawValue) open")
            _ = try await storage.rowStore.count(table: table, where: nil)
        }
        #expect(try await FactDerivationBindingStore.hasProtocolSchema(storage: storage))
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        try await kit.close(handle)
    }

    @Test("the 1.13 -> 1.14 capsule on a reopened 1.13 estate reads its bindings and results through declarations")
    func coordinationCapsuleReadsDeclaredTables() async throws {
        let url = estateURL("v1-13")
        let estateID = UUID()
        let resultID = try await historical1_13(at: url, estateID: estateID)

        let storage = try reopened(url, estateID: estateID,
                                   ladderDeclares: [LocusKitSchema.schema, PreferredWorkerStore.schemaDeclaration])
        try await DerivationCoordinationMigration.run(
            storage: storage, admission: mintSchemaUpgradeAdmission(), now: reopenNow)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_14)
        #expect(try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) == 21)
        let fact = try #require(try await storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text("bound")), orderBy: [], limit: 1, offset: nil).first)
        #expect(fact["derivation_result_id"] == .text(resultID))
        await storage.close()
    }

    /// A real 1.13 layout (LocusKit v20, derivations v1, the other 1.13
    /// components and the 1.13 composite version), with one fact bound to a staged result, written on its own instance and closed.
    private func historical1_13(at url: URL, estateID: UUID) async throws -> String {
        let storage = try sqlite(at: url, estateID: estateID)
        let old = GeniusLocusKitSchema.preP14EstateSchemaDeclaration
        let locus = LocusKitSchema.schema
        let names = Set(locus.tables.map(\.name))
        try await storage.open(schema: SchemaDeclaration(kitID: locus.kitID, version: 20,
            tables: old.tables.filter { names.contains($0.name) }, indices: locus.indices))
        try await storage.open(schema: GeniusLocusKitSchema.derivationsV1Declaration)
        let opened = [locus.kitID, DerivationStore.schemaDeclaration.kitID, PreferredWorkerStore.schemaDeclaration.kitID]
        for component in GeniusLocusKitSchema.componentDeclarations where !opened.contains(component.kitID) {
            try await storage.open(schema: component)
        }
        try await storage.open(schema: GeniusLocusKitSchema.historicalMigrationDeclaration(old))
        try await EstateFormatStore(storage: storage).stamp(.v1_13, now: reopenNow)
        let table = try #require(old.tables.first { $0.name == "kg_facts" })
        var values: [String: TypedValue] = [:]
        for column in table.columns {
            if column.nullable { values[column.name] = .null }
            else if let value = column.defaultValue { values[column.name] = value }
            else {
                switch column.type {
                case .text: values[column.name] = .text("")
                case .int: values[column.name] = .int(0)
                case .bitmap: values[column.name] = .bitmap(0)
                case .timestamp: values[column.name] = .timestamp(reopenNow)
                case .float: values[column.name] = .float(0)
                default: throw StorageError.invalidQuery(detail: "unexpected required historical fact field")
                }
            }
        }
        for (key, value) in ["id": "bound", "subject": "kept", "predicate": "is", "object": "unchanged",
                             "sourceDrawerID": "source", "sourceDigest": "source-digest"] {
            values[key] = .text(value)
        }
        _ = try await storage.rowStore.insert(table: "kg_facts", values: values)
        let revision = SourceRevision(estateID: "estate", sourceID: "source",
            contentDigest: "source-digest", contextRevision: "content-kind:0")
        let work = WorkKey(sourceRevision: revision, taskID: "facts", semanticRecipeID: "recipe",
            catalogID: "catalog", targetPolicyRevision: "policy")
        let result = try DerivationResult(workKey: work, producerDeviceID: "device", packageID: "package",
            providerRecipeID: "provider", qualityProfileID: "quality", outcome: .completeEmpty,
            coverage: .init(requestedShapeIDs: ["shape"], coveredRangesByShape: [:], complete: true),
            artifactRefs: [], createdAt: 1)
        try await DerivationStore(storage: storage).stage(result)
        _ = try await storage.rowStore.insert(table: "fact_derivation_bindings", values: [
            "id": .text("bound"), "result_id": .text(result.resultID),
            "source_revision_digest": .text(try revision.digest()),
            "work_key_digest": .text(try work.digest()), "content_kind": .int(0)])
        await storage.close()
        return result.resultID
    }
}
