import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SQLite3
import Testing

/// Recall time convergence on a fixture SQLite estate: every whole-second
/// `recall_trace.recalledAt` is rewritten in the millisecond form at the same
/// instant, millisecond rows and every other column are left, and a second
/// pass writes nothing. Rust twin:
/// `rust/schema-migrations/tests/recall_time_convergence_tests.rs`.
@Suite("Recall time convergence", .scratchDirectory)
struct RecallTimeConvergenceTests {
    @Test("whole-second rows become milliseconds at the same instant; a second pass writes nothing")
    func wholeSecondRowsConverge() async throws {
        let url = TestScratch.directory.appendingPathComponent("recall-time-convergence-\(UUID()).sqlite")
        defer { for suffix in ["", "-wal", "-shm"] { try? FileManager.default.removeItem(atPath: url.path + suffix) } }
        let first = try storage(url)
        try await first.open(schema: LocusKitSchema.schema)
        try seed(url, id: "a", recalledAt: "2026-10-05T17:22:00Z")
        try seed(url, id: "b", recalledAt: "1969-12-31T23:59:59Z")
        try seed(url, id: "c", recalledAt: "2026-10-05T17:22:00.500Z")
        let before = try await rows(first)

        // The pass gets a storage NOT opened with the LocusKit schema, as
        // `mootx01 upgrade` hands it, so `recalledAt` reads as stored text.
        let raw = try storage(url)
        let report = try await RecallTimeConvergence.run(storage: raw, admission: mintSchemaUpgradeAdmission())
        await raw.close()
        var expected = RecallTimeConvergenceReport()
        expected.examined = 3
        expected.rewritten = 2
        #expect(report == expected)
        #expect(try storedTexts(url) == [
            "a": "2026-10-05T17:22:00.000Z", "b": "1969-12-31T23:59:59.000Z", "c": "2026-10-05T17:22:00.500Z",
        ])
        // Same instants, same every other column.
        let after = try await rows(first)
        #expect(after.keys.sorted() == before.keys.sorted())
        #expect(after == before)
        await first.close()

        // A fresh raw storage, as the next `mootx01 upgrade` would hand it.
        let second = try storage(url)
        var again = RecallTimeConvergenceReport()
        again.examined = 3
        #expect(try await RecallTimeConvergence.run(storage: second, admission: mintSchemaUpgradeAdmission()) == again)
        await second.close()
    }

    /// A stored text of the whole-second length that the reader refuses (a
    /// lowercase `t`/`z`, hour 24; PERSISTENCEKIT_SPEC I-3) is left unchanged
    /// and counted, and the valid row beside it is still rewritten: one refused
    /// row never fails the step.
    @Test("a refused text is counted and left; the valid row beside it is rewritten")
    func refusedTextIsCountedNotFatal() async throws {
        let url = TestScratch.directory.appendingPathComponent("recall-time-convergence-\(UUID()).sqlite")
        defer { for suffix in ["", "-wal", "-shm"] { try? FileManager.default.removeItem(atPath: url.path + suffix) } }
        let schema = try storage(url)
        try await schema.open(schema: LocusKitSchema.schema)
        await schema.close()
        try seed(url, id: "lower", recalledAt: "2026-10-05t17:22:00z")
        try seed(url, id: "hour24", recalledAt: "2026-10-05T24:00:00Z")
        try seed(url, id: "ok", recalledAt: "2026-10-05T17:22:00Z")
        let raw = try storage(url)
        var expected = RecallTimeConvergenceReport()
        expected.examined = 3
        expected.rewritten = 1
        expected.unreadable = 2
        #expect(try await RecallTimeConvergence.run(storage: raw, admission: mintSchemaUpgradeAdmission()) == expected)
        #expect(try storedTexts(url) == [
            "lower": "2026-10-05t17:22:00z", "hour24": "2026-10-05T24:00:00Z", "ok": "2026-10-05T17:22:00.000Z",
        ])
        expected.rewritten = 0
        #expect(try await RecallTimeConvergence.run(storage: raw, admission: mintSchemaUpgradeAdmission()) == expected)
        await raw.close()
    }

    /// Handed a storage opened with the LocusKit schema, the pass sees decoded
    /// timestamps, not stored text: a caller error, raised before any write,
    /// never a green report that rewrote nothing.
    @Test("a schema-opened storage is a caller error")
    func schemaOpenedStorageThrows() async throws {
        let url = TestScratch.directory.appendingPathComponent("recall-time-convergence-\(UUID()).sqlite")
        defer { for suffix in ["", "-wal", "-shm"] { try? FileManager.default.removeItem(atPath: url.path + suffix) } }
        let opened = try storage(url)
        try await opened.open(schema: LocusKitSchema.schema)
        try seed(url, id: "a", recalledAt: "2026-10-05T17:22:00Z")
        await #expect(throws: RecallTimeConvergenceError.schemaOpenedStorage) {
            try await RecallTimeConvergence.run(storage: opened, admission: mintSchemaUpgradeAdmission())
        }
        #expect(try storedTexts(url) == ["a": "2026-10-05T17:22:00Z"])
        await opened.close()
    }

    @Test("an estate without the LocusKit schema has nothing to do")
    func nothingToDo() async throws {
        let url = TestScratch.directory.appendingPathComponent("recall-time-convergence-\(UUID()).sqlite")
        defer { for suffix in ["", "-wal", "-shm"] { try? FileManager.default.removeItem(atPath: url.path + suffix) } }
        let empty = try storage(url)
        // A migrations ledger with another kit in it and no LocusKit row.
        try await empty.open(schema: SchemaDeclaration(kitID: "Unrelated", version: 1, tables: []))
        #expect(try await RecallTimeConvergence.run(storage: empty, admission: mintSchemaUpgradeAdmission()) == RecallTimeConvergenceReport())
        await empty.close()
    }
}
