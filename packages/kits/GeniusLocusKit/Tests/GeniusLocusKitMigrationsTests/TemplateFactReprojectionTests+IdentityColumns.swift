import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

// TemplateFactReprojectionTests: a canonical row whose identity columns disagree with its payload
// is left alone.

extension TemplateFactReprojectionTests {
    /// Re-projection reads payloads through the shared decoder
    /// and identity check, as readers do, so a canonical row whose columns
    /// disagree with its payload (which readers skip and the canonical payload
    /// convergence leaves alone) is not rewritten here either.
    @Test("a canonical row whose identity columns disagree with its payload is left alone")
    func mismatchedIdentityColumnsAreLeftAlone() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await estate(directory.appendingPathComponent("estate.sqlite"))
        let canonicalID = Column(table: "kg_fact_canonical_values", name: "fact_id")
        _ = try await storage.rowStore.update(table: "kg_fact_canonical_values",
            values: ["normalized_value": .text("something else")], where: .eq(canonicalID, .text("fact-reproject")))
        func rows() async throws -> ([String: TypedValue], [String: TypedValue]) {
            let fact = try #require(try await storage.rowStore.query(table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text("fact-reproject")), orderBy: [], limit: 1, offset: nil).first)
            let canonical = try #require(try await storage.rowStore.query(table: "kg_fact_canonical_values",
                where: .eq(canonicalID, .text("fact-reproject")), orderBy: [], limit: 1, offset: nil).first)
            return (fact.values, canonical.values)
        }
        let before = try await rows()
        var expected = Self.expectedFirst
        expected.examined -= 1; expected.rewritten -= 1
        #expect(try await TemplateFactReprojection.run(storage: storage, library: try Self.library()) == expected)
        let after = try await rows()
        #expect(after.0 == before.0)
        #expect(after.1 == before.1)
        await storage.close()
    }
}
