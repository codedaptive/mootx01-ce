// EncryptionPendingTests.swift
//
// The file decides (rulings R-32, R-38, R-40, R-55): a SQLite estate whose
// file starts with the plaintext header opens plaintext even when a
// full-database key is configured, and reports `encryptionPending`; an absent
// or empty file is new and is created keyed; any other file opens keyed; an
// empty file with other hard links is refused. The file state comes from
// EstateEncryption's `detectEstateFileState` (R-43). Swift keys from the
// Keychain through the configuration, so there is no `db.key` or backup case here.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport

@Suite("SQLite encryption pending", .persistenceScratchDirectory)
struct EncryptionPendingTests {

    private static let schema = SchemaDeclaration(
        kitID: "EncryptionPending", version: 1,
        tables: [TableDeclaration(name: "items", columns: [.text("id"), .text("val", nullable: true)], primaryKey: ["id"])])

    private static let key = Data((0..<32).map { UInt8(truncatingIfNeeded: $0 &* 13 &+ 1) })
    private static let plaintextMagic = Data("SQLite format 3\0".utf8)

    private func configuration(_ url: URL, _ encryption: EstateEncryptionConfig) -> EstateConfiguration {
        EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), encryptionConfig: encryption)
    }

    private func open(_ url: URL, _ encryption: EstateEncryptionConfig) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: configuration(url, encryption))
        try await storage.open(schema: Self.schema)
        return storage
    }

    private func header(_ url: URL) throws -> Data { try Data(contentsOf: url).prefix(16) }

    private func insert(_ storage: SQLiteStorage, _ id: String, _ val: String) async throws {
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text(id), "val": .text(val)])
    }

    private func val(_ storage: any Storage, _ id: String) async throws -> String? {
        let rows = try await storage.rowStore.query(table: "items",
            where: .eq(Column(table: "items", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil)
        guard case .text(let s)? = rows.first?["val"] else { return nil }
        return s
    }

    @Test func configuredKeyOnAPlaintextFileOpensPlaintextAndReportsPending() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let plain = try await open(url, .plaintext)
        try await insert(plain, "a", "before")
        #expect(plain.encryptionPending == false)
        await plain.close()

        let keyed = try await open(url, .fullDatabase(key: Self.key))
        #expect(keyed.encryptionPending, "a configured key on a plaintext file is pending")
        #expect(try keyed.configuration.encryptionConfig.fullDatabaseKeyHex == nil,
                "the storage reports the plaintext configuration it opened with")
        #expect(try await val(keyed, "a") == "before", "the plaintext estate opens and reads")
        try await insert(keyed, "b", "after")
        await keyed.close()
        #expect(try header(url) == Self.plaintextMagic, "the file stays plaintext until upgrade")
    }

    @Test func configuredKeyOnAnEmptyFileCreatesItKeyed() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        #expect(FileManager.default.createFile(atPath: url.path, contents: Data()))
        let keyed = try await open(url, .fullDatabase(key: Self.key))
        #expect(keyed.encryptionPending == false, "an empty file is new, not pending")
        try await insert(keyed, "a", "keyed")
        await keyed.close()
        #expect(try header(url) != Self.plaintextMagic, "the new estate is encrypted")
    }

    @Test func configuredKeyOnAnAbsentFileCreatesItKeyed() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let keyed = try await open(url, .fullDatabase(key: Self.key))
        #expect(keyed.encryptionPending == false)
        try await insert(keyed, "a", "keyed")
        await keyed.close()
        #expect(try header(url) != Self.plaintextMagic)
    }

    /// Anything that is not plaintext opens keyed with the configured key.
    @Test func configuredKeyOnAnEncryptedFileOpensKeyed() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let first = try await open(url, .fullDatabase(key: Self.key))
        try await insert(first, "a", "secret")
        await first.close()

        let again = try await open(url, .fullDatabase(key: Self.key))
        #expect(again.encryptionPending == false)
        #expect(try again.configuration.encryptionConfig.fullDatabaseKeyHex != nil)
        #expect(try await val(again, "a") == "secret")
        await again.close()
    }

    /// An encrypted file with no key configured is refused at construction,
    /// naming the state, not opened keyless to fail later.
    @Test func encryptedFileWithNoConfiguredKeyIsRefused() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let first = try await open(url, .fullDatabase(key: Self.key))
        try await insert(first, "a", "secret")
        await first.close()

        do {
            _ = try SQLiteStorage(configuration: configuration(url, .plaintext))
            Issue.record("an encrypted estate must not open without its key")
        } catch StorageError.backendUnavailable(let reason) {
            #expect(reason.contains(url.path), "the refusal names the path: \(reason)")
            #expect(reason.contains("no whole-file key"), "the refusal names the state: \(reason)")
        }
    }

    /// R-55 (EstateEncryption Caller duty 9): an empty file with a second hard
    /// link is not a new estate. The open refuses at either name, saying it
    /// has other links, and writes nothing into the shared inode.
    @Test func emptyFileWithAnotherLinkIsRefusedAtEitherName() throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        #expect(FileManager.default.createFile(atPath: url.path, contents: Data()))
        let other = PersistenceScratchDirectory.url("elsewhere.sqlite")
        try FileManager.default.linkItem(at: url, to: other)

        for name in [url, other] {
            do {
                _ = try SQLiteStorage(configuration: configuration(name, .fullDatabase(key: Self.key)))
                Issue.record("an empty file with other links must not open at \(name.path)")
            } catch StorageError.backendUnavailable(let reason) {
                #expect(reason.contains("other links"), "the refusal says it has other links: \(reason)")
                #expect(reason.contains(name.path), "the refusal names the path: \(reason)")
            }
        }
        let size = try FileManager.default.attributesOfItem(atPath: url.path)[.size] as? Int
        #expect(size == 0, "nothing was written")
    }

    @Test func encryptionPendingDefaultsToFalse() {
        #expect(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)).encryptionPending == false)
    }
}
