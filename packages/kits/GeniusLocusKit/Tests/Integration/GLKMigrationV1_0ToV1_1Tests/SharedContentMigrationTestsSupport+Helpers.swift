#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// Per-behaviour helpers for the SharedContentMigrationTests suite: the raw reserve=12 file builder
// and header reader, the fresh estate builder, the frozen-control checks and the protected-vector read.

/// Raw-SQLite fixture failures (foreign-geometry file construction).
enum SCMFixtureError: Error, CustomStringConvertible {
    case rawSQLite(String)
    var description: String {
        switch self {
        case let .rawSQLite(step): return "raw SQLite fixture failed at: \(step)"
        }
    }
}

extension SharedContentMigrationTests {
    /// Pre-create an EMPTY plaintext SQLite file carrying per-page reserved
    /// bytes = 12 — the geometry Apple's SEE-provisioned `/usr/bin/sqlite3`
    /// writes for per-page IVs, as real estates carry.
    ///
    /// `SQLITE_FCNTL_RESERVE_BYTES` (opcode 38) must run before the first page
    /// write for the value to land in file-header byte 20; there is no
    /// equivalent PRAGMA. The estate is then built on top of this file by the
    /// normal open path, so every page it writes carries the foreign geometry.
    func makeForeignGeometryFile() throws -> URL {
        let url = TestScratch.directory
            .appendingPathComponent("glk-scm-geo-\(UUID().uuidString).sqlite3")
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(
            url.path, &db,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX,
            nil) == SQLITE_OK, let db
        else { throw SCMFixtureError.rawSQLite("open") }
        var reserve: Int32 = 12
        guard sqlite3_file_control(db, nil, SQLITE_FCNTL_RESERVE_BYTES, &reserve) == SQLITE_OK
        else { sqlite3_close_v2(db); throw SCMFixtureError.rawSQLite("reserve fcntl") }
        guard sqlite3_exec(db, "PRAGMA journal_mode = WAL;", nil, nil, nil) == SQLITE_OK
        else { sqlite3_close_v2(db); throw SCMFixtureError.rawSQLite("enable WAL") }
        sqlite3_close_v2(db)
        return url
    }

    /// Read file-header byte 20 (SQLite file format 3 §1.3.8, reserved space
    /// per page). Returns nil when the file is shorter than the 100-byte header.
    func reserveBytes(at url: URL) throws -> UInt8? {
        let data = try Data(contentsOf: url)
        return data.count >= 100 ? data[20] : nil
    }

    /// A created-and-opened estate with no legacy layout and no format row,
    /// the same shape `freshEstateBypassesAndNeverCreatesLegacyTables`
    /// (SharedContentMigrationTests.swift) builds.
    func makeFreshEstate() async throws
        -> (kit: GeniusLocusKit, handle: EstateHandle, storage: any Storage, url: URL)
    {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scm-fresh-stamp")
        let (storage, url) = try scratchStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (kit, handle, storage, url)
    }

    func expectFrozenRetirementRetained(
        _ storage: any Storage, compositeVersion: Int
    ) async throws {
        let owner = RemovedSourceStore.schemaDeclaration
        try #require(try await storage.tableExists("removed_sources"))
        #expect(try await storage.rowStore.count(table: "removed_sources", where: nil) == 0)
        #expect(try await storage.currentSchemaVersion(for: owner.kitID) == owner.version)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID)
            == compositeVersion)
        let replicated = GeniusLocusKitSchema.replicationDeclaration.tables.map(\.name)
        #expect(replicated.contains("corpus_index_state"))
        #expect(!replicated.contains("removed_sources"))
    }

    func protectedVectorPayload(_ storage: any Storage, itemID: String) async throws -> Data? {
        let rows = try await storage.rowStore.query(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
                .eq(Column(table: "vectors", name: "model_id"), .text("unrelated-lane-v1"))
            ]),
            orderBy: [], limit: nil, offset: nil)
        guard let row = rows.first, case let .blob(data)? = row["payload"] else { return nil }
        return data
    }
}

#endif
