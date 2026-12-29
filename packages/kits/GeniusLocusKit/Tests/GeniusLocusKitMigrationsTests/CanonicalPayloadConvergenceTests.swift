import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

/// Canonical payload format convergence: every Rust-format row of
/// the shared vector `LocusKit/Tests/Conformance/canonical_payload_v1.json` is
/// rewritten to the vector's exact shared-format bytes; shared-format rows and
/// unreadable rows are left; a second pass changes nothing. Rust twin:
/// `rust/schema-migrations/tests/canonical_payload_convergence_tests.rs`.
@Suite("Canonical payload convergence", .scratchDirectory)
struct CanonicalPayloadConvergenceTests {
    @Test func rustFormatRowsBecomeTheVectorBytesAndASecondPassChangesNothing() async throws {
        let url = temporaryURL()
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = try storage(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let vector = try Self.vector()
        for item in vector.cases { try await seed(storage, factID: "rust-\(item.name)", payload: item.legacyRust) }
        // A row already in the shared format, and two rows in neither format.
        try await seed(storage, factID: "shared", payload: vector.cases[2].payload)
        try await seed(storage, factID: "junk", payload: #"{"not":"a canonical value"}"#)
        let badKind = vector.cases[0].legacyRust.replacingOccurrences(of: #""assertion_kind":"asserted""#,
                                                                     with: #""assertion_kind":"guessed""#)
        #expect(badKind != vector.cases[0].legacyRust)
        try await seed(storage, factID: "rust-bad-kind", payload: badKind)
        let before = try await payloads(storage)

        var expected = CanonicalPayloadConvergenceReport()
        expected.examined = 15; expected.rewritten = 12; expected.current = 1; expected.unreadable = 2
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == expected)
        let after = try await payloads(storage)
        for item in vector.cases { #expect(after["rust-\(item.name)"] == item.payload, "\(item.name)") }
        for kept in ["shared", "junk", "rust-bad-kind"] { #expect(after[kept] == before[kept], "\(kept)") }

        // Every converted row reads back through the product reader.
        let values = try await FactCanonicalValueStore.values(factIDs: vector.cases.map { "rust-\($0.name)" },
                                                              rowStore: storage.rowStore)
        #expect(values.count == vector.cases.count)
        for item in vector.cases {
            let value = FactCanonicalValueStore.decodePayload(Data(item.payload.utf8))
            #expect(values["rust-\(item.name)"] == value, "\(item.name)")
        }
        // The rows the pass leaves are skipped by readers, never the upgrade
        // error, so a read that includes them succeeds after the pass.
        let left = try await FactCanonicalValueStore.values(factIDs: ["shared", "junk", "rust-bad-kind"],
                                                            rowStore: storage.rowStore)
        #expect(Array(left.keys) == ["shared"])

        var again = CanonicalPayloadConvergenceReport()
        again.examined = 15; again.current = 13; again.unreadable = 2
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == again)
        #expect(try await payloads(storage) == after)
    }

    /// More rows than one page (256): every row is converted exactly once.
    @Test func thePassPagesPastTheFirstPage() async throws {
        let url = temporaryURL()
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = try storage(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let item = try Self.vector().cases[0]
        for index in 0..<600 { try await seed(storage, factID: String(format: "fact-%04d", index), payload: item.legacyRust) }
        var expected = CanonicalPayloadConvergenceReport()
        expected.examined = 600; expected.rewritten = 600
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == expected)
        #expect(try await payloads(storage).values.allSatisfy { $0 == item.payload })
        var again = CanonicalPayloadConvergenceReport()
        again.examined = 600; again.current = 600
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == again)
    }

    /// Rows whose fact id is not text (written outside the kit, here a BLOB)
    /// fill whole pages without stalling the pass; each is counted unreadable once.
    @Test func nonTextFactIDsNeitherStallNorVanish() async throws {
        let url = temporaryURL()
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = try storage(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let item = try Self.vector().cases[0]
        try await seed(storage, factID: "text-id", payload: item.legacyRust)
        var connection: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &connection, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        #expect(opened == SQLITE_OK)
        let sql = "insert into kg_fact_canonical_values(fact_id,catalog_id,shape_id,value_type,normalized_value,"
            + "temporal_precision,payload_version,canonical_payload) values(randomblob(8),'c','s','text','v',NULL,1,"
            + "CAST('\(item.legacyRust)' AS BLOB))"
        for _ in 0..<300 { #expect(sqlite3_exec(connection, sql, nil, nil, nil) == SQLITE_OK) }
        sqlite3_close(connection)
        var expected = CanonicalPayloadConvergenceReport()
        expected.examined = 301; expected.rewritten = 1; expected.unreadable = 300
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == expected)
    }

    /// An estate that never registered the canonical-value table has nothing to do.
    @Test func anEstateWithoutTheTableConvergesNothing() async throws {
        let url = temporaryURL()
        defer { try? FileManager.default.removeItem(at: url) }
        let storage = try storage(url)
        try await storage.open(schema: GeniusLocusKitSchema.estateSchemaDeclaration)
        #expect(try await CanonicalPayloadConvergence.run(storage: storage) == CanonicalPayloadConvergenceReport())
    }
}
