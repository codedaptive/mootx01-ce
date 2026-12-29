import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport
import Testing

// P14DerivationCoordinationMigrationTests: the real 1.13 layout keeps legacy rows and backfills
// only verified bindings, and conflicting markers refuse without stamping.

extension P14DerivationCoordinationMigrationTests {
    @Test("real 1.13 layout preserves legacy rows and backfills only verified bindings; retry is stable")
    func preservesAndBackfills() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await historical(directory.appendingPathComponent("estate.sqlite"))
        try await fact("legacy", source: "", storage: storage)
        try await fact("bound", source: "source", storage: storage)
        let resultID = try await bind("bound", source: "source", storage: storage)
        _ = try await storage.rowStore.insert(table: "corpus_wing_lexicon_payload", values: [
            "model_id": .text("model"), "generation": .text("generation"), "term": .text("term"), "payload": .blob(Data([4, 5, 6]))])
        _ = try await storage.rowStore.insert(table: "kg_fact_canonical_values", values: [
            "fact_id": .text("legacy"), "catalog_id": .text("catalog"), "shape_id": .text("shape"),
            "value_type": .text("string"), "normalized_value": .text("kept"), "payload_version": .int(1),
            "canonical_payload": .json(Data("{}".utf8))])
        let before = try await row("legacy", storage)
        #expect(before["derivation_result_id"] == nil)
        try await DerivationCoordinationMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) == 21)
        #expect(try await row("bound", storage)["derivation_result_id"] == .text(resultID))
        let legacy = try await row("legacy", storage)
        #expect(legacy["derivation_result_id"] == .null)
        for (key, value) in before.values { #expect(legacy[key] == value) }
        #expect(try await storage.rowStore.count(table: "derivation_work_claims", where: nil) == 0)
        #expect(try await storage.rowStore.count(table: "model_provider_registrations", where: nil) == 0)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_14)
        try await DerivationCoordinationMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now.addingTimeInterval(1))
        #expect(try await storage.rowStore.count(table: "kg_facts", where: nil) == 2)
        let payload = try await storage.rowStore.query(table: "corpus_wing_lexicon_payload", where: nil, orderBy: [], limit: 1, offset: nil).first
        #expect(payload?["payload"] == .blob(Data([4, 5, 6])))
        let canonical = try await storage.rowStore.query(table: "kg_fact_canonical_values", where: nil, orderBy: [], limit: 1, offset: nil).first
        #expect(canonical?["normalized_value"] == .text("kept"))
        #expect(try await storage.rowStore.count(table: "derivation_results", where: nil) == 1)
        #expect(try await storage.rowStore.count(table: "fact_derivation_bindings", where: nil) == 1)
        #expect(try await row("bound", storage)["derivation_result_id"] == .text(resultID))
    }

    @Test("source mismatch and conflicting partial-upgrade markers refuse without stamping")
    func refusesConflict() async throws {
        for conflict in [false, true] {
            let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: directory) }
            let storage = try await historical(directory.appendingPathComponent("estate.sqlite"))
            try await fact("bound", source: "source", storage: storage)
            _ = try await bind("bound", source: conflict ? "source" : "other-source", storage: storage)
            if conflict {
                _ = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                    resolveForeignKey: UnreachableForeignKeyResolver(), through: 21)
                _ = try await storage.rowStore.update(table: "kg_facts", values: ["derivation_result_id": .text("other-result")],
                    where: .eq(Column(table: "kg_facts", name: "id"), .text("bound")))
            }
            await #expect(throws: DerivationCoordinationMigration.Error.self) {
                try await DerivationCoordinationMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
            }
            #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_13)
            #expect(try await row("bound", storage)["derivation_result_id"] == (conflict ? .text("other-result") : .null))
        }
    }
}
