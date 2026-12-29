import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

// TemplateFactReprojectionTests: when a rewrite keeps operational bit 14 (factVectorsIndexed).

extension TemplateFactReprojectionTests {
    @Test("a rewrite that leaves the triple unchanged keeps operational bit 14")
    func searchProjectionOnlyRewriteKeepsBitFourteen() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await estate(directory.appendingPathComponent("estate.sqlite"))
        // fact-assistant already carries its projection; a stale search
        // projection is the only thing the pass rewrites on it.
        let id = Column(table: "kg_facts", name: "id")
        _ = try await storage.rowStore.update(table: "kg_facts", values: ["searchProjection": .text("stale")],
                                              where: .eq(id, .text("fact-assistant")))
        var expected = Self.expectedFirst
        expected.rewritten += 1; expected.unchanged -= 1
        #expect(try await TemplateFactReprojection.run(storage: storage, library: try Self.library()) == expected)
        let row = try #require(try await storage.rowStore.query(table: "kg_facts", where: .eq(id, .text("fact-assistant")),
                                                                orderBy: [], limit: 1, offset: nil).first)
        #expect(row["searchProjection"] != .text("stale"))
        #expect(row["operationalBitmap"] == .bitmap(Self.seededOperational))
        await storage.close()
    }

    @Test("a retired fact's rewritten triple keeps operational bit 14 for the retired-fact sweep")
    func retiredFactKeepsBitFourteen() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await estate(directory.appendingPathComponent("estate.sqlite"))
        // fact-decision is re-projected to a new triple; withdrawn, its set bit 14
        // means vector rows still await deletion, so the rewrite must keep it.
        let id = Column(table: "kg_facts", name: "id")
        _ = try await storage.rowStore.update(table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(Int64(State.withdrawn.rawValue))], where: .eq(id, .text("fact-decision")))
        #expect(try await TemplateFactReprojection.run(storage: storage, library: try Self.library()) == Self.expectedFirst)
        let row = try #require(try await storage.rowStore.query(table: "kg_facts", where: .eq(id, .text("fact-decision")),
                                                                orderBy: [], limit: 1, offset: nil).first)
        #expect(row["subject"] == .text("Bob"))
        #expect(row["operationalBitmap"] == .bitmap(Self.seededOperational))
        await storage.close()
    }
}
