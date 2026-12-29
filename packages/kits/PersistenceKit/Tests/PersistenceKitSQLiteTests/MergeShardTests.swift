// MergeShardTests.swift
//
// `SQLiteStorage.mergeShard(url:copySQL:)`: attach a shard as `shard` under
// the estate's own key, run the copy statements in one transaction, commit,
// always detach. The gate case (another task's open transaction) is the
// `.mergeShard` case of `ForeignWriteGateTests` (`eachDDLCallWaitsAlone`); the
// plaintext `KEY ''` case is in `KeylessConformanceTests`.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLite mergeShard", .persistenceScratchDirectory)
struct MergeShardTests {

    private static let schema = SchemaDeclaration(
        kitID: "MergeShard",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.text("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    private static let copyItems = "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id"

    /// A fresh directory inside the test case's scratch directory, removed
    /// with it when the case ends.
    private func makeDir(_ tag: String) throws -> URL {
        let dir = try PersistenceScratchDirectory.directory("merge-shard-\(tag)")
        return dir
    }

    private func storage(_ url: URL, encryption: EstateEncryptionConfig = .plaintext) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), encryptionConfig: encryption))
        try await storage.open(schema: Self.schema)
        return storage
    }

    /// A shard at `url` holding `rows` (id, val), keyed like an estate with
    /// the same configuration.
    private func writeShard(_ url: URL, _ rows: [(String, String)],
                            encryption: EstateEncryptionConfig = .plaintext) async throws {
        let shard = try await storage(url, encryption: encryption)
        for (id, val) in rows {
            _ = try await shard.rowStore.insert(table: "items", values: ["id": .text(id), "val": .text(val)])
        }
        await shard.close()
    }

    private func val(_ storage: any Storage, _ id: String) async throws -> String? {
        let rows = try await storage.rowStore.query(table: "items",
            where: .eq(Column(table: "items", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil)
        guard case .text(let s)? = rows.first?["val"] else { return nil }
        return s
    }

    private func count(_ storage: any Storage) async throws -> Int {
        try await storage.rowStore.count(table: "items", where: nil)
    }

    @Test func plaintextMergeCopiesRowsAndDetaches() async throws {
        let dir = try makeDir("plain")
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"))
        _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("a"), "val": .text("estate")])
        let s1 = dir.appendingPathComponent("estate.shard-1.sqlite"), s2 = dir.appendingPathComponent("estate.shard-2.sqlite")
        try await writeShard(s1, [("b", "shard-1"), ("c", "shard-1")])
        try await writeShard(s2, [("c", "shard-2"), ("d", "shard-2")])

        try await estate.mergeShard(url: s1, copySQL: [Self.copyItems])
        try await estate.mergeShard(url: s2, copySQL: [Self.copyItems])

        #expect(try await val(estate, "a") == "estate")
        #expect(try await val(estate, "b") == "shard-1")
        #expect(try await val(estate, "c") == "shard-2", "OR REPLACE: the later shard wins")
        #expect(try await val(estate, "d") == "shard-2")
        #expect(try await count(estate) == 4)
        await estate.close()
    }

    @Test func failingCopyRollsBackAndDetaches() async throws {
        let dir = try makeDir("fail")
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"))
        let shard = dir.appendingPathComponent("estate.shard.sqlite")
        try await writeShard(shard, [("b", "shard")])

        await #expect(throws: (any Error).self, "the second statement must fail the merge") {
            try await estate.mergeShard(url: shard, copySQL: [
                Self.copyItems, "INSERT INTO no_such_table SELECT * FROM shard.items"])
        }
        #expect(try await val(estate, "b") == nil, "the first statement's rows must be rolled back")
        _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("after"), "val": .text("estate")])
        try await estate.mergeShard(url: shard, copySQL: [Self.copyItems])
        #expect(try await val(estate, "b") == "shard", "the shard was detached after the failure")
        await estate.close()
    }

    @Test func missingShardFails() async throws {
        let dir = try makeDir("missing")
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"))
        await #expect(throws: (any Error).self, "copying from a shard with no items table must fail") {
            try await estate.mergeShard(url: dir.appendingPathComponent("absent.sqlite"), copySQL: [Self.copyItems])
        }
        _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("after"), "val": .text("estate")])
        await estate.close()
    }

    /// The shard is attached under the estate's own full-database key.
    @Test func explicitKeyMergeUsesTheEstateConfigurationKey() async throws {
        let dir = try makeDir("explicit-key")
        let key = Data((0..<32).map { UInt8(truncatingIfNeeded: $0 &* 7 &+ 3) })
        let shardURL = dir.appendingPathComponent("estate.shard.sqlite")
        try await writeShard(shardURL, [("e", "explicit")], encryption: .fullDatabase(key: key))
        let header = try Data(contentsOf: shardURL).prefix(16)
        #expect(header != Data("SQLite format 3\0".utf8), "the shard must be encrypted under the explicit key")

        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"), encryption: .fullDatabase(key: key))
        try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
        #expect(try await val(estate, "e") == "explicit")
        await estate.close()
    }

    /// The merge opens its own BEGIN IMMEDIATE, which cannot nest, and SQLite
    /// accepts the ATTACH inside an open transaction but cannot DETACH the
    /// shard until that transaction ends; so the merge is refused before the
    /// connection is touched, the transaction still commits its own write, and
    /// a merge after it succeeds.
    @Test func mergeInsideOwnTransactionIsRefusedAndLeavesNoShardAttached() async throws {
        let dir = try makeDir("own-tx")
        let shardURL = dir.appendingPathComponent("estate.shard.sqlite")
        try await writeShard(shardURL, [("s", "shard")])
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"))

        try await estate.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("t"), "val": .text("txn")])
            await #expect(throws: StorageError.self, "mergeShard inside a transaction must be refused") {
                try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
            }
        }
        #expect(try await val(estate, "t") == "txn", "the transaction's own write committed")
        #expect(try await val(estate, "s") == nil, "nothing was merged")
        try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
        #expect(try await val(estate, "s") == "shard", "a merge after the transaction attaches the shard again")
        await estate.close()
    }

    // MARK: - SQLiteShard: the shard writer

    private static let shardDDL = "CREATE TABLE \"items\" (\"id\" TEXT PRIMARY KEY NOT NULL, \"val\" TEXT)"

    @Test func shardCreateRefusesAnExistingFile() async throws {
        let dir = try makeDir("shard-exclusive")
        let url = dir.appendingPathComponent("estate.shard.sqlite")
        try Data("someone else's shard".utf8).write(to: url)
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"))
        #expect(throws: (any Error).self, "an existing file must be refused") {
            _ = try SQLiteShard(url: url, configuration: estate.configuration)
        }
        #expect(try Data(contentsOf: url) == Data("someone else's shard".utf8), "the existing file is untouched")
        await estate.close()
    }

    @Test func shardKeyedWithTheExplicitEstateKeyMerges() async throws {
        let dir = try makeDir("shard-explicit")
        let key = Data((0..<32).map { UInt8(truncatingIfNeeded: $0 &* 11 &+ 5) })
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"), encryption: .fullDatabase(key: key))
        let url = dir.appendingPathComponent("estate.shard.sqlite")
        let shard = try SQLiteShard(url: url, configuration: estate.configuration)
        try shard.exec(Self.shardDDL)
        try shard.insert(table: "items", columns: ["id", "val"],
                         rows: [[.text("a"), .text("one")], [.text("b"), .text("two")]])
        shard.close()
        #expect(try Data(contentsOf: url).prefix(16) != Data("SQLite format 3\0".utf8),
                "the shard is encrypted under the estate's key")

        try await estate.mergeShard(url: url, copySQL: [Self.copyItems])
        #expect(try await val(estate, "a") == "one")
        #expect(try await val(estate, "b") == "two")
        SQLiteShard.removeFile(at: url)
        #expect(!FileManager.default.fileExists(atPath: url.path), "removeFile deletes the shard")
        await estate.close()
    }

    @Test func shardInsertRejectsAnUnsafeIdentifier() async throws {
        let dir = try makeDir("shard-ident")
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"))
        let shard = try SQLiteShard(url: dir.appendingPathComponent("estate.shard.sqlite"), configuration: estate.configuration)
        try shard.exec(Self.shardDDL)
        #expect(throws: StorageError.invalidIdentifier(name: "items\"; DROP TABLE items; --")) {
            try shard.insert(table: "items\"; DROP TABLE items; --", columns: ["id"], rows: [[.text("x")]])
        }
        #expect(throws: StorageError.invalidIdentifier(name: "id\" OR 1")) {
            try shard.insert(table: "items", columns: ["id\" OR 1"], rows: [[.text("x")]])
        }
        shard.close()
        await estate.close()
    }

    /// Owner-only (0600), and in WAL mode
    /// (a write leaves a `-wal` sidecar until close).
    @Test func shardFileIsOwnerOnly() async throws {
        let dir = try makeDir("shard-mode")
        let estate = try await storage(dir.appendingPathComponent("estate.sqlite"))
        let url = dir.appendingPathComponent("estate.shard.sqlite")
        let shard = try SQLiteShard(url: url, configuration: estate.configuration)
        try shard.exec(Self.shardDDL)
        #expect(FileManager.default.fileExists(atPath: url.path + "-wal"), "the shard is in WAL mode")
        shard.close()
        let mode = try FileManager.default.attributesOfItem(atPath: url.path)[.posixPermissions] as? Int
        #expect(mode.map { $0 & 0o777 } == 0o600)
        await estate.close()
    }
}
