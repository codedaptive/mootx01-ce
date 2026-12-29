// ReopenDeclaredReadsTests.swift
//
// The opening contract on a reopened estate (S-197, S-205 item 5, S-220,
// S-221 R3, SPEC B-17): every GLK read or write on an estate that already
// exists on disk goes through a declaration registered on that storage
// instance first, with no DDL and no write.
//
// Each gate writes the estate with one SQLite instance, closes it, and reads it
// through a NEW instance wrapped in `UndeclaredTableRefusingStorage`, which
// refuses a row operation on any table no `open`, `migrate` or `openExisting`
// on that instance declared (S-197's rule, emulated in this zone, S-220). A
// gate on the writing instance would pass by accident, because declarations
// are per instance.
//
//   stamp      — the format stamp of a reopened estate is read through a
//                declaration (glk_estate_format.updated_at decodes as a
//                timestamp on a fresh instance), and every B-17 outcome holds
//                under the refusal: current opens; older is migration
//                required and newer unsupported; no format table, or an unregistered table with
//                no row, is migration required; an unregistered table with a
//                readable current row opens; a registered table with no row,
//                or a noninteger component, is a storage failure.
//   prefs      — a reopened estate's preferences read their stored values,
//                through the table and through the coordinator, not defaults.
//   prepare    — after `prepare` on a reopened current estate, the four
//                post-prepare passes run without a refusal.
//   kinds      — a reopened LocusOnly and CorpusOnly estate has every
//                GLK-owned source-store table declared after open.
//   LocusKit   — for every kind, open alone declares the format and
//                derivation tables GLK's acceptance source reads for LocusKit.
//   1.13       — the 1.13 -> 1.14 capsule on a reopened 1.13 estate reads its
//                bindings and results through declarations and stamps 1.14.
//
// The stamp gates are `ReopenFormatStampTests` in this file; the others are
// `ReopenDeclaredTablesTests` in ReopenDeclaredTablesTests.swift.
//
// Rust twins: rust/tests/reopen_declared_reads.rs (stamp, prefs, kinds and the
// frozen open) and rust/schema-migrations/tests/reopen_post_prepare_tests.rs (prepare
// and 1.13).

import Foundation
import Testing
import FactExtractionKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport

let reopenNow = Date(timeIntervalSince1970: 1_790_400_000)
let reopenOwner = OwnerCredentials(ownerIdentifier: "reopen-declared-reads")

/// A plaintext SQLite storage over `url` for `estateID`.
func sqlite(at url: URL, estateID: UUID) throws -> SQLiteStorage {
    try SQLiteStorage(configuration: EstateConfiguration(
        estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5.0)))
}

/// A fresh estate file path in this test case's scratch directory.
func estateURL(_ name: String) -> URL {
    TestScratch.directory.appendingPathComponent("\(name)-\(UUID().uuidString).sqlite3")
}

/// Provision a `kind` estate at `url`, run `seed` on it, and close it.
func provisionAndClose(
    _ kind: EstateKind, at url: URL, estateID: UUID,
    seed: (GeniusLocusKit, EstateHandle) async throws -> Void = { _, _ in }
) async throws {
    let kit = GeniusLocusKit()
    let handle = try await kit.provision(
        newDatabase: try newEstateDatabase(at: url),
        storage: try sqlite(at: url, estateID: estateID), owner: reopenOwner,
        params: EstateProvisionParams(estateName: "Reopen", kind: kind, zoomWindowLow: 1, zoomWindowHigh: 10,
                                      frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral), now: reopenNow)
    try await seed(kit, handle)
    try await kit.close(handle)
}

/// A new instance over `url`, wrapped so undeclared row operations are refused.
func reopened(
    _ url: URL, estateID: UUID, ladderDeclares: [SchemaDeclaration] = []
) throws -> UndeclaredTableRefusingStorage {
    UndeclaredTableRefusingStorage(wrapping: try sqlite(at: url, estateID: estateID), ladderDeclares: ladderDeclares)
}

/// What `requireCurrent()` did on one reopened instance.
enum ReopenOutcome: Equatable, Sendable {
    case accepted
    case migrationRequired
    case unsupported(EstateFormatVersion)
    case storage
    case other(String)
}

private func check(_ storage: any Storage) async -> ReopenOutcome {
    do {
        try await EstateFormatStore(storage: storage).requireCurrent()
        return .accepted
    } catch EstateFormatError.migrationRequired {
        return .migrationRequired
    } catch let EstateFormatError.unsupported(found, _) {
        return .unsupported(found)
    } catch EstateFormatError.storage {
        return .storage
    } catch {
        return .other(String(describing: error))
    }
}

@Suite("Reopen: the stamp is read through a declaration (B-17 under the refusal)", .scratchDirectory)
struct ReopenFormatStampTests {

    @Test("a reopened stamped estate reads its stamp through the refusal, and updated_at decodes as a timestamp")
    func stampReadsThroughADeclaration() async throws {
        let url = estateURL("stamp")
        let estateID = UUID()
        try await provisionAndClose(.glk, at: url, estateID: estateID)

        let storage = try reopened(url, estateID: estateID)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        await storage.close()

        // Fresh-instance decode, no wrapper: SQLite reads an undeclared table by
        // storage class (the timestamp comes back as text); after the stamp read
        // the table is declared, so it decodes as its declared type.
        let raw = try sqlite(at: url, estateID: estateID)
        _ = try await EstateFormatStore(storage: raw).readIfPresent()
        let row = try #require(try await raw.rowStore.query(
            table: "glk_estate_format", where: nil, orderBy: [], limit: 1, offset: nil).first)
        guard case .timestamp? = row["updated_at"] else {
            Issue.record("updated_at decoded as \(String(describing: row["updated_at"])), not a timestamp")
            await raw.close()
            return
        }
        await raw.close()
    }

    @Test("an older stamp on a reopened estate is migration required, a newer one unsupported", arguments: [
        (EstateFormatVersion.v1_18, ReopenOutcome.migrationRequired),
        (EstateFormatVersion(major: 9, minor: 9), ReopenOutcome.unsupported(EstateFormatVersion(major: 9, minor: 9))),
    ])
    func otherStampIsRefused(stamp: EstateFormatVersion, expected: ReopenOutcome) async throws {
        let url = estateURL("stamp-other")
        let estateID = UUID()
        let writer = try sqlite(at: url, estateID: estateID)
        try await EstateFormatStore(storage: writer).stamp(stamp, now: reopenNow)
        await writer.close()

        let storage = try reopened(url, estateID: estateID)
        #expect(await check(storage) == expected)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        await storage.close()
    }

    @Test("a reopened substrate with no format table is migration required")
    func noFormatTableIsMigrationRequired() async throws {
        let url = estateURL("stamp-none")
        let estateID = UUID()
        let writer = try sqlite(at: url, estateID: estateID)
        _ = try await LocusKit.Estate.create(storage: writer, owner: reopenOwner, now: reopenNow)
        await writer.close()

        let storage = try reopened(url, estateID: estateID)
        #expect(await check(storage) == .migrationRequired)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        await storage.close()
    }

    /// An estate whose format table was created under kit GeniusLocusKit, so the GLKEstateFormat ledger reads 0.
    private func unregisteredFormatTable(at url: URL, estateID: UUID, row: Bool) async throws {
        let writer = try sqlite(at: url, estateID: estateID)
        try await writer.open(schema: SchemaDeclaration(kitID: "GeniusLocusKit", version: 1,
            tables: EstateFormatStore.schemaDeclaration.tables))
        if row {
            _ = try await writer.rowStore.upsert(table: "glk_estate_format", values: [
                "id": .text("estate-format"),
                "major": .int(Int64(EstateFormatVersion.current.major)),
                "minor": .int(Int64(EstateFormatVersion.current.minor)),
                "updated_at": .timestamp(reopenNow),
            ], conflictColumns: ["id"])
        }
        #expect(try await writer.currentSchemaVersion(for: EstateFormatStore.schemaDeclaration.kitID) == 0)
        await writer.close()
    }

    @Test("an unregistered format table with a readable current row opens on a reopened estate")
    func unregisteredReadableRowOpens() async throws {
        let url = estateURL("stamp-unregistered-row")
        let estateID = UUID()
        try await unregisteredFormatTable(at: url, estateID: estateID, row: true)

        let storage = try reopened(url, estateID: estateID)
        #expect(await check(storage) == .accepted)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        await storage.close()
    }

    @Test("an unregistered format table with no row is migration required on a reopened estate")
    func unregisteredNoRowIsMigrationRequired() async throws {
        let url = estateURL("stamp-unregistered-empty")
        let estateID = UUID()
        try await unregisteredFormatTable(at: url, estateID: estateID, row: false)

        let storage = try reopened(url, estateID: estateID)
        #expect(await check(storage) == .migrationRequired)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        await storage.close()
    }

    @Test("a registered format table with no row is a storage failure on a reopened estate")
    func registeredNoRowIsStorage() async throws {
        let url = estateURL("stamp-registered-empty")
        let estateID = UUID()
        let writer = try sqlite(at: url, estateID: estateID)
        try await writer.migrate(to: EstateFormatStore.schemaDeclaration)
        await writer.close()

        let storage = try reopened(url, estateID: estateID)
        #expect(await check(storage) == .storage)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        await storage.close()
    }

    @Test("a registered singleton with a noninteger component is a storage failure on a reopened estate",
          arguments: ["major", "minor"])
    func malformedComponentIsStorage(column: String) async throws {
        let url = estateURL("stamp-malformed")
        let estateID = UUID()
        let writer = try sqlite(at: url, estateID: estateID)
        try await writer.migrate(to: EstateFormatStore.schemaDeclaration)
        var values: [String: TypedValue] = [
            "id": .text("estate-format"), "major": .int(1), "minor": .int(19), "updated_at": .timestamp(reopenNow),
        ]
        values[column] = .text("not-a-number")
        _ = try await writer.rowStore.upsert(table: "glk_estate_format", values: values, conflictColumns: ["id"])
        await writer.close()

        let storage = try reopened(url, estateID: estateID)
        #expect(await check(storage) == .storage)
        #expect(storage.ledger.refused.isEmpty, "refused: \(storage.ledger.refused)")
        await storage.close()
    }
}
