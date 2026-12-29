import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct EncryptionModeOffOpenIntegrationTests: WithIndicesDroppedFixture {
    private static let garbage = Data([1, 2, 3, 4, 5, 6, 7])
    private static let key = Data(repeating: 0x42, count: 32)
    private static let magic = Data("SQLite format 3\0".utf8)

    private func config(_ url: URL, encryption: EstateEncryptionConfig = .off) -> EstateConfiguration {
        EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), encryptionConfig: encryption)
    }

    private func createEstate(_ url: URL, encryption: EstateEncryptionConfig = .plaintext) async throws {
        let storage = try SQLiteStorage(configuration: config(url, encryption: encryption))
        try await storage.open(schema: Self.schema)
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("a"), "value": .text("saved")])
        await storage.close()
    }

    private func makeAside(_ url: URL) async throws -> URL {
        try await createEstate(url)
        let aside = URL(fileURLWithPath: url.path + ".pre-encryption")
        try FileManager.default.moveItem(at: url, to: aside)
        return aside
    }

    @Test(arguments: [false, true])
    func offNewFileIsCreatedPlaintext(keyPresent: Bool) async throws {
        let dir = try PersistenceScratchDirectory.directory("new-\(keyPresent)")
        let url = dir.appendingPathComponent("estate.sqlite")
        let keyURL = dir.appendingPathComponent("db.key")
        if keyPresent { try Self.garbage.write(to: keyURL) }
        let storage = try SQLiteStorage(configuration: config(url))
        #expect(!storage.encryptionPending)
        try await storage.open(schema: Self.schema)
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("new"), "value": .text("written")])
        await storage.close()
        #expect(try Data(contentsOf: url).prefix(16) == Self.magic)
        if keyPresent {
            #expect(try Data(contentsOf: keyURL) == Self.garbage)
        } else {
            #expect(!FileManager.default.fileExists(atPath: keyURL.path))
        }
    }

    @Test func offEmptyFileOpensPlaintext() async throws {
        let dir = try PersistenceScratchDirectory.directory("empty")
        let url = dir.appendingPathComponent("estate.sqlite")
        let keyURL = dir.appendingPathComponent("db.key")
        try Data().write(to: url)
        try Self.garbage.write(to: keyURL)
        let storage = try SQLiteStorage(configuration: config(url))
        #expect(!storage.encryptionPending)
        try await storage.open(schema: Self.schema)
        await storage.close()
        #expect(try Data(contentsOf: url).prefix(16) == Self.magic)
        #expect(try Data(contentsOf: keyURL) == Self.garbage)
    }

    @Test func offPlaintextFileOpensPlaintext() async throws {
        let dir = try PersistenceScratchDirectory.directory("plaintext")
        let url = dir.appendingPathComponent("estate.sqlite")
        let keyURL = dir.appendingPathComponent("db.key")
        try await createEstate(url)
        try Self.garbage.write(to: keyURL)
        let storage = try SQLiteStorage(configuration: config(url))
        #expect(!storage.encryptionPending)
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 1)
        await storage.close()
        #expect(try Data(contentsOf: url).prefix(16) == Self.magic)
        #expect(try Data(contentsOf: keyURL) == Self.garbage)
    }

    @Test func offCiphertextFileIsRefusedNamingEstatePath() async throws {
        let dir = try PersistenceScratchDirectory.directory("ciphertext")
        let url = dir.appendingPathComponent("estate.sqlite")
        let keyURL = dir.appendingPathComponent("db.key")
        try await createEstate(url, encryption: .fullDatabase(key: Self.key))
        try #require(try Data(contentsOf: url).prefix(16) != Self.magic)
        try Self.key.write(to: keyURL)
        do {
            let storage = try SQLiteStorage(configuration: config(url))
            await storage.close()
            Issue.record("Expected ciphertext refusal")
        } catch StorageError.backendUnavailable(let reason) {
            #expect(reason.contains(url.path))
            #expect(!reason.contains("db.key"))
        } catch {
            Issue.record("Expected backendUnavailable, got \(error)")
        }
        #expect(try Data(contentsOf: keyURL) == Self.key)
    }

    @Test func offAbsentFileBesideAsideIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("absent-aside")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try await makeAside(url)
        let bytes = try Data(contentsOf: aside)
        let keyURL = dir.appendingPathComponent("db.key")
        try Self.garbage.write(to: keyURL)
        do {
            let storage = try SQLiteStorage(configuration: config(url))
            await storage.close()
            Issue.record("Expected orphan refusal")
        } catch StorageError.backendError(let text) {
            #expect(text.contains(aside.standardizedFileURL.path))
        } catch {
            Issue.record("Expected orphan backendError, got \(error)")
        }
        #expect(!FileManager.default.fileExists(atPath: url.path))
        #expect(try Data(contentsOf: aside) == bytes)
        #expect(try Data(contentsOf: keyURL) == Self.garbage)
    }

    @Test func offEmptyFileBesideAsideIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("empty-aside")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try await makeAside(url)
        let bytes = try Data(contentsOf: aside)
        let keyURL = dir.appendingPathComponent("db.key")
        try Data().write(to: url)
        try Self.garbage.write(to: keyURL)
        do {
            let storage = try SQLiteStorage(configuration: config(url))
            await storage.close()
            Issue.record("Expected orphan refusal")
        } catch StorageError.backendError(let text) {
            #expect(text.contains(aside.standardizedFileURL.path))
        } catch {
            Issue.record("Expected orphan backendError, got \(error)")
        }
        #expect(try Data(contentsOf: url).isEmpty)
        #expect(try Data(contentsOf: aside) == bytes)
        #expect(try Data(contentsOf: keyURL) == Self.garbage)
    }

    #if DEBUG
    @Test func offAdmissionReadsNoKey() async throws {
        let dir = try PersistenceScratchDirectory.directory("admission-plaintext")
        let url = dir.appendingPathComponent("estate.sqlite")
        let keyURL = dir.appendingPathComponent("db.key")
        try await createEstate(url)
        SQLiteOpenStepSeams.shared.register(.admissionBeforeFirstSQL, estate: url) { _ in
            try? Self.garbage.write(to: keyURL)
        }
        defer { SQLiteOpenStepSeams.shared.clear(estate: url) }
        let storage = try #require(try SQLiteStorage.admit(configuration: config(url)))
        #expect(!storage.encryptionPending)
        guard case .plaintext? = storage.admittedFileState else {
            Issue.record("expected an admitted plaintext file, got \(String(describing: storage.admittedFileState))")
            await storage.close()
            return
        }
        await storage.close()
        #expect(try Data(contentsOf: keyURL) == Self.garbage)
        #expect(try Data(contentsOf: url).prefix(16) == Self.magic)
    }
    #endif

    @Test func offAdmissionRefusesCiphertextNamingEstatePath() async throws {
        let dir = try PersistenceScratchDirectory.directory("admission-ciphertext")
        let url = dir.appendingPathComponent("estate.sqlite")
        let keyURL = dir.appendingPathComponent("db.key")
        try await createEstate(url, encryption: .fullDatabase(key: Self.key))
        try #require(try Data(contentsOf: url).prefix(16) != Self.magic)
        try Self.key.write(to: keyURL)
        do {
            let storage = try SQLiteStorage.admit(configuration: config(url))
            await storage?.close()
            Issue.record("Expected ciphertext refusal")
        } catch StorageError.backendUnavailable(let reason) {
            #expect(reason.contains(url.path))
            #expect(!reason.contains("db.key"))
        } catch {
            Issue.record("Expected backendUnavailable, got \(error)")
        }
        #expect(try Data(contentsOf: keyURL) == Self.key)
    }

    @Test func offShardStaysPlaintext() throws {
        let dir = try PersistenceScratchDirectory.directory("shard")
        let estateURL = dir.appendingPathComponent("estate.sqlite")
        let shardURL = dir.appendingPathComponent("shard.sqlite")
        let keyURL = dir.appendingPathComponent("db.key")
        try Self.garbage.write(to: keyURL)
        let shard = try SQLiteShard(url: shardURL, configuration: config(estateURL))
        try shard.exec("CREATE TABLE items (id TEXT PRIMARY KEY, value TEXT)")
        try shard.insert(table: "items", columns: ["id", "value"], rows: [[.text("a"), .text("saved")]])
        shard.close()
        #expect(try Data(contentsOf: shardURL).prefix(16) == Self.magic)
        #expect(try Data(contentsOf: keyURL) == Self.garbage)
    }
}
