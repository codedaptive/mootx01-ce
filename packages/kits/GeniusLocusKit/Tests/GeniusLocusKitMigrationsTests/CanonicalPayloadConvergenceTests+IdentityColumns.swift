import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

// CanonicalPayloadConvergenceTests: identity columns are rewritten from the converted value, and
// a row whose identity columns disagree with its payload is left alone.

extension CanonicalPayloadConvergenceTests {
    /// Identity columns are rewritten from the converted value, so a row keeps
    /// passing the reader's cross-check against them.
    @Test func aConvertedRowKeepsItsIdentityColumns() async throws {
        let url = temporaryURL()
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = try storage(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        try await seed(storage, factID: "dated", payload: try Self.vector().cases[2].legacyRust)
        func columns() async throws -> [String: TypedValue] {
            let row = try #require(try await storage.rowStore.query(table: "kg_fact_canonical_values",
                where: .eq(Column(table: "kg_fact_canonical_values", name: "fact_id"), .text("dated")),
                orderBy: [], limit: 1, offset: nil).first)
            return row.values.filter { $0.key != "canonical_payload" }
        }
        let before = try await columns()
        _ = try await CanonicalPayloadConvergence.run(storage: storage)
        #expect(try await columns() == before)
    }

    /// A Rust-format row whose identity columns disagree with its payload was
    /// skipped by readers before the upgrade; the pass leaves it unchanged
    /// (counted unreadable) rather than rewriting the columns to match.
    @Test func aRowWhoseColumnsDisagreeIsLeftAlone() async throws {
        let url = temporaryURL()
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = try storage(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        try await seed(storage, factID: "mismatched", payload: try Self.vector().cases[0].legacyRust)
        _ = try await storage.rowStore.update(table: "kg_fact_canonical_values",
            values: ["normalized_value": .text("something else")],
            where: .eq(Column(table: "kg_fact_canonical_values", name: "fact_id"), .text("mismatched")))
        let before = try await payloads(storage)
        var expected = CanonicalPayloadConvergenceReport()
        expected.examined = 1; expected.unreadable = 1
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == expected)
        #expect(try await payloads(storage) == before)
        #expect(try await FactCanonicalValueStore.values(factIDs: ["mismatched"], rowStore: storage.rowStore).isEmpty)
    }

    /// The temporal precision column is an identity column too: `insert`
    /// writes it, so a row whose column disagrees with its payload is left alone.
    @Test func aRowWhoseTemporalPrecisionDisagreesIsLeftAlone() async throws {
        let url = temporaryURL()
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = try storage(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        try await seed(storage, factID: "dated", payload: try Self.vector().cases[2].legacyRust)
        _ = try await storage.rowStore.update(table: "kg_fact_canonical_values", values: ["temporal_precision": .text("year")],
            where: .eq(Column(table: "kg_fact_canonical_values", name: "fact_id"), .text("dated")))
        let before = try await payloads(storage)
        var expected = CanonicalPayloadConvergenceReport()
        expected.examined = 1; expected.unreadable = 1
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == expected)
        #expect(try await payloads(storage) == before)
    }
}
