// PostgreSQLStrictReadTests+Live.swift
//
// PostgreSQLStrictReadTests: the live strict reads, the JSON bind and the lenient scan
// (PostgreSQLStrictReadTests.swift holds the suite and its traits).

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import NIOCore
import PersistenceKit
import PostgresNIO
import SubstrateTypes
import Testing

extension PostgreSQLStrictReadTests {
    // MARK: - Live

    @Test(.freshPostgreSQLDatabase) func liveJSONWritesThroughTheRowStoreAndReadsBack() async throws {
        try await withLiveStorage { storage in
            let doc = Data("{\"k\":\"é\",\"n\":[1,2]}".utf8)
            try await storage.rowStore.insert(table: "docs", values: ["id": .text("a"), "doc": .json(doc)])
            let rows = try await storage.rowStore.query(
                table: "docs", where: .eq(Column(table: "docs", name: "id"), .text("a")))
            guard case .json(let back)? = rows.first?["doc"] else {
                Issue.record("the JSON row reads back as .json, got \(String(describing: rows.first))"); return
            }
            // JSONB stores a parsed value; the server's text puts a space after
            // each separator. Compare as JSON.
            let read = try JSONSerialization.jsonObject(with: back) as? NSDictionary
            let wrote = try JSONSerialization.jsonObject(with: doc) as? NSDictionary
            #expect(read == wrote)
            print("liveJSONWritesThroughTheRowStoreAndReadsBack: \(String(decoding: back, as: UTF8.self))")
        }
    }

    @Test(.freshPostgreSQLDatabase) func liveUnreadableRevokedAtRaisesAndNeverReadsAsLive() async throws {
        try await withLiveStorage { storage in
            for id in ["g1", "g2", "g3"] {
                try await storage.rowStore.insert(table: "grants", values: [
                    "id": .text(id), "revoked_at": .timestamp(Date(timeIntervalSince1970: 1_780_272_100.5))])
            }
            try await storage.rowStore.insert(table: "docs", values: ["id": .text("kept"), "doc": .json(Data("[1]".utf8))])
            // The column takes a type the declared `.timestamp` cannot decode.
            try await execute(#"ALTER TABLE "grants" ALTER COLUMN "revoked_at" TYPE TEXT USING "revoked_at"::text"#,
                              on: storage)
            do {
                // All three rows match, so the throw on the first leaves two
                // rows unread in the stream.
                let rows = try await storage.rowStore.query(table: "grants", where: nil)
                Issue.record("an unreadable revoked_at must raise, read \(rows)")
            } catch StorageError.corruptStoredValue(let table, let column, let text) {
                #expect(table == "grants")
                #expect(column == "revoked_at")
                print("liveUnreadableRevokedAtRaisesAndNeverReadsAsLive: corruptStoredValue(\(table), \(column), \(text))")
            }
            // The read threw with rows still unread. The pool holds one
            // connection, so this query runs on that same connection: it must
            // return its own row, not leftovers of the abandoned stream.
            let after = try await storage.rowStore.query(table: "docs", where: nil)
            #expect(after.count == 1)
            #expect(after.first?["id"] == .text("kept"))
        }
    }

    /// A stored schema version that does not read as a 32-bit integer raises;
    /// read as 0 it would replay the ladder from the start. 2^31 is the first
    /// value past the 32-bit integer range, so it is refused.
    @Test(.freshPostgreSQLDatabase) func liveNonIntegerSchemaVersionRaises() async throws {
        try await withLiveStorage { storage in
            try await execute(#"INSERT INTO "_storagekit_meta" ("key", "value") VALUES ('schema_version:BadVersionKit', 'abc'), ('schema_version:WideVersionKit', '2147483648')"#,
                              on: storage)
            for kit in ["BadVersionKit", "WideVersionKit"] {
                do {
                    let version = try await storage.currentSchemaVersion(for: kit)
                    Issue.record("\(kit): the schema version must raise, read \(version)")
                } catch StorageError.corruptStoredValue(let table, let column, let text) {
                    #expect(table == "_storagekit_meta")
                    #expect(column == "value")
                    print("liveNonIntegerSchemaVersionRaises: corruptStoredValue(\(table), \(column), \(text))")
                }
            }
        }
    }

    /// JSON bytes that are not UTF-8 are refused before the statement runs,
    /// and inside a block the refusal ends the block as a failed statement
    /// does (B-2c, B-21): the next operation and the commit raise
    /// `transactionEnded`.
    @Test(.freshPostgreSQLDatabase) func liveRefusedJSONBindEndsTheTransactionBlock() async throws {
        try await withLiveStorage { storage in
            await #expect {
                try await storage.transaction { txn in
                    do {
                        _ = try await txn.rowStore.insert(table: "docs", values: [
                            "id": .text("bad"), "doc": .json(Data([0x7b, 0xff, 0x7d]))])
                        Issue.record("JSON that is not UTF-8 must not bind")
                    } catch StorageError.backendError(let text) {
                        #expect(text.hasPrefix("json value is not UTF-8"))
                    }
                    do {
                        _ = try await txn.rowStore.insert(table: "docs", values: [
                            "id": .text("after"), "doc": .json(Data("{}".utf8))])
                        Issue.record("a write after the refused bind must be refused")
                    } catch StorageError.transactionEnded {
                        print("liveRefusedJSONBindEndsTheTransactionBlock: the next write raised transactionEnded")
                    }
                }
            } throws: { error in
                if case StorageError.transactionEnded = error { return true }
                return false
            }
            let stored = try await storage.rowStore.query(table: "docs", where: nil)
            #expect(stored.isEmpty, "nothing from the ended block is stored")
        }
    }

    @Test(.freshPostgreSQLDatabase) func liveShortFingerprintRaises() async throws {
        try await withLiveStorage { storage in
            try await execute(#"INSERT INTO "docs" ("id", "doc", "fp") VALUES ('s1', '{}'::jsonb, decode('0102', 'hex')), ('s2', '{}'::jsonb, decode('0102', 'hex'))"#,
                              on: storage)
            try await storage.rowStore.insert(table: "grants", values: ["id": .text("kept")])
            do {
                let rows = try await storage.rowStore.query(table: "docs", where: nil)
                Issue.record("a 2-byte fingerprint must raise, read \(rows)")
            } catch StorageError.corruptStoredValue(_, let column, let text) {
                #expect(column == "fp")
                #expect(text == "postgres read failed: fingerprint is 2 bytes, not 32")
                print("liveShortFingerprintRaises: \(text)")
            }
            // As above: a row was left unread, and the one pooled connection
            // returns exactly the next query's own row.
            let after = try await storage.rowStore.query(table: "grants", where: nil)
            #expect(after.count == 1)
            #expect(after.first?["id"] == .text("kept"))
        }
    }

    // MARK: - Live lenient scan (PERSISTENCEKIT_SPEC § lenient scan)

    @Test(.freshPostgreSQLDatabase) func liveLenientScanSkipsOnlyTheUnreadableRow() async throws {
        try await withLiveStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            let result = try await storage.rowStore.querySkipCorrupt(
                table: "docs", where: nil, orderBy: [OrderClause(column: Column(table: "docs", name: "id"))],
                limit: nil, offset: nil, columns: nil)
            expectTwoReadableOneSkipped(result, "liveLenientScanSkipsOnlyTheUnreadableRow")
            // The strict read of the same table still raises.
            await #expect(throws: StorageError.self) {
                _ = try await storage.rowStore.query(table: "docs", where: nil)
            }
            // Every row was drained: the one pooled connection answers the next query.
            let one = try await storage.rowStore.query(
                table: "docs", where: .eq(Column(table: "docs", name: "id"), .text("r1")))
            #expect(one.count == 1)
        }
    }

    @Test(.freshPostgreSQLDatabase) func liveLenientScanSkipsInsideATransactionBlock() async throws {
        try await withLiveStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            let result = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.querySkipCorrupt(
                    table: "docs", where: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
            }
            expectTwoReadableOneSkipped(result, "liveLenientScanSkipsInsideATransactionBlock")
        }
    }

    @Test(.freshPostgreSQLDatabase) func liveLenientScanSkipsThroughTheCache() async throws {
        let cache = EstateCacheConfig(enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0)
        try await withLiveStorage(cache: cache) { storage in
            #expect(storage.rowStore is CachingRowStore, "the cache wraps the PostgreSQL row store")
            try await plantThreeRowsOneUnreadable(on: storage)
            let result = try await storage.rowStore.querySkipCorrupt(
                table: "docs", where: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
            expectTwoReadableOneSkipped(result, "liveLenientScanSkipsThroughTheCache")
        }
    }
}
