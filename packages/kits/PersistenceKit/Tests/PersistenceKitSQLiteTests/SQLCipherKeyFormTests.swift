// SQLCipherKeyFormTests.swift
//
// The whole-file key reaches SQL only as `"x'<hex>'"` (PRAGMA key, ATTACH ...
// KEY), so every site checks it first with `SQLCipherRawKey.literal(forKeyHex:)`:
// exactly 64 ASCII hex bytes, either case. A key in any other form is refused
// with `invalidConfiguration` whose text never carries the key; it never falls
// through to a plaintext attach or to SQLCipher's passphrase path. No key
// (nil or "") still means plaintext.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLCipher key form", .persistenceScratchDirectory)
struct SQLCipherKeyFormTests {

    /// 64 fullwidth digits: every one passes `Character.isHexDigit`, but each
    /// is three UTF-8 bytes and none is ASCII.
    static let fullwidth = String(repeating: "\u{FF10}", count: 64)
    static let validLower = String(repeating: "0123456789abcdef", count: 4)
    /// The fixed refusal text both ports use (`SQLCipherRawKey.refusalReason`).
    static let refusal = "the whole-file key is not a 32-byte raw key (64 ASCII hex characters)"

    /// Every malformed key the check must refuse, with a name for the failure.
    static let malformed: [(String, String)] = [
        ("fullwidth digits", fullwidth),
        ("63 hex characters", String(validLower.dropLast())),
        ("65 hex characters", validLower + "a"),
        ("64 non-hex characters", String(repeating: "g", count: 64)),
        ("quote injection", "00'\"; DROP TABLE items; --" + String(repeating: "0", count: 37)),
        ("hex plus a combining accent", String(validLower.dropLast()) + "e\u{301}"),
    ]

    /// `body` throws `invalidConfiguration` with the fixed reason, and neither
    /// the reason nor the error's description carries `key`.
    func expectRefusal(_ key: String, _ name: String,
                       _ body: () async throws -> Void) async {
        do {
            try await body()
            Issue.record("\(name): the key was accepted")
        } catch {
            guard case StorageError.invalidConfiguration(let reason) = error else {
                Issue.record("\(name): expected invalidConfiguration, got \(error)")
                return
            }
            #expect(reason == Self.refusal, "\(name)")
            #expect(!"\(error)".contains(key), "\(name): the refusal must not echo the key")
        }
    }

    @Test("the check refuses every malformed key and accepts 64 ASCII hex in either case")
    func checkRefusesMalformedKeys() async throws {
        #expect(SQLCipherRawKey.refusalReason == Self.refusal)
        for (name, key) in Self.malformed {
            await expectRefusal(key, name) { _ = try SQLCipherRawKey.literal(forKeyHex: key) }
        }
        let upper = Self.validLower.uppercased()
        #expect(try SQLCipherRawKey.literal(forKeyHex: Self.validLower) == "\"x'\(Self.validLower)'\"")
        #expect(try SQLCipherRawKey.literal(forKeyHex: upper) == "\"x'\(upper)'\"")
        #expect(try SQLCipherRawKey.literal(forKeyHex: nil) == nil)
        #expect(try SQLCipherRawKey.literal(forKeyHex: "") == nil)
    }

    @Test("a connection refuses a malformed key before the file is created")
    func connectionRefusesMalformedKeyBeforeOpen() async throws {
        let dir = try PersistenceScratchDirectory.directory("key-form-connection")
        for (index, (name, key)) in Self.malformed.enumerated() {
            let url = dir.appendingPathComponent("estate-\(index).sqlite")
            await expectRefusal(key, name) {
                _ = try SQLiteConnection(url: url, busyTimeout: 5, keyHex: key)
            }
            #expect(!FileManager.default.fileExists(atPath: url.path), "\(name): nothing is created")
        }
    }

    @Test("the shard merge refuses a malformed key instead of attaching the shard as plaintext")
    func mergeRefusesMalformedKey() async throws {
        let dir = try PersistenceScratchDirectory.directory("key-form-merge")
        let shardURL = dir.appendingPathComponent("shard.sqlite")
        let plaintextShard = try SQLiteConnection(url: shardURL, busyTimeout: 5)
        try plaintextShard.exec("CREATE TABLE sentinel (id TEXT)")
        plaintextShard.close()
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5)))
        try await estate.open(schema: SchemaDeclaration(kitID: "KeyForm", version: 1, tables: []))
        for (name, key) in Self.malformed {
            await expectRefusal(key, name) {
                try await estate.backend.mergeShard(url: shardURL, copySQL: [], keyHex: key)
            }
        }
        // Nothing was left attached, and no key still attaches plaintext.
        try await estate.backend.mergeShard(url: shardURL, copySQL: [], keyHex: nil)
        try await estate.backend.mergeShard(url: shardURL, copySQL: [], keyHex: "")
        await estate.close()
    }

    @Test("a FullDatabase key that is not 32 bytes is refused at open, at shard create and never opens plaintext")
    func wrongLengthConfiguredKeyIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("key-form-config")
        for count in [0, 16, 31, 33, 64] {
            let config = EstateEncryptionConfig.fullDatabase(key: Data(repeating: 0xAB, count: count))
            let estateURL = dir.appendingPathComponent("estate-\(count).sqlite")
            let hex = String(repeating: "ab", count: count)
            await expectRefusal(count == 0 ? "\u{0}" : hex, "\(count)-byte key at open") {
                _ = try SQLiteStorage(configuration: EstateConfiguration(
                    estateID: UUID(), backend: .sqlite(url: estateURL, busyTimeout: 5), encryptionConfig: config))
            }
            #expect(!FileManager.default.fileExists(atPath: estateURL.path), "\(count)-byte key: nothing is created")

            let shardURL = dir.appendingPathComponent("shard-\(count).sqlite")
            await expectRefusal(count == 0 ? "\u{0}" : hex, "\(count)-byte key at shard create") {
                _ = try SQLiteShard(url: shardURL, configuration: EstateConfiguration(
                    estateID: UUID(), backend: .sqlite(url: estateURL, busyTimeout: 5), encryptionConfig: config))
            }
            #expect(!FileManager.default.fileExists(atPath: shardURL.path), "\(count)-byte key: no shard is claimed")
        }
    }

    @Test("a valid key still opens, writes a keyed shard and merges it")
    func validKeyStillOpensAndMerges() async throws {
        let dir = try PersistenceScratchDirectory.directory("key-form-valid")
        let config = EstateEncryptionConfig.fullDatabase(key: Data((0..<32).map { UInt8($0 &* 7 &+ 3) }))
        let estateURL = dir.appendingPathComponent("estate.sqlite")
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: estateURL, busyTimeout: 5), encryptionConfig: config)
        let schema = SchemaDeclaration(kitID: "KeyForm", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id")], primaryKey: ["id"])])
        let estate = try SQLiteStorage(configuration: configuration)
        try await estate.open(schema: schema)

        let shardURL = dir.appendingPathComponent("shard.sqlite")
        let shard = try SQLiteShard(url: shardURL, configuration: estate.configuration)
        try shard.exec("CREATE TABLE items (id TEXT PRIMARY KEY NOT NULL)")
        try shard.insert(table: "items", columns: ["id"], rows: [[.text("k")]])
        shard.close()
        let header = try Data(contentsOf: shardURL).prefix(16)
        #expect(header != Data("SQLite format 3\u{0}".utf8), "the shard is encrypted")

        try await estate.mergeShard(url: shardURL,
            copySQL: ["INSERT INTO items (id) SELECT id FROM shard.items"])
        #expect(try await estate.rowStore.count(table: "items", where: nil) == 1)
        await estate.close()
    }
}
