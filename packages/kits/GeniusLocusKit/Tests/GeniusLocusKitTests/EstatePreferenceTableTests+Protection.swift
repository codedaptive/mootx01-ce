// EstatePreferenceTableTests+Protection.swift
// EstatePreferenceTableTests: the stored bytes per encryption mode and the plaintext-key opt-in (suite declared in EstatePreferenceTableTests.swift).

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private func freshDirectory() throws -> URL {
    let url = FileManager.default.temporaryDirectory.appendingPathComponent("estate-prefs-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url
}

private func sqliteStorage(_ encryption: EstateEncryptionConfig, at url: URL) throws -> SQLiteStorage {
    try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0),
                                                         encryptionConfig: encryption))
}

/// Every byte of the database file and its WAL/SHM siblings.
private func storedBytes(of url: URL) throws -> Data {
    var all = Data()
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let file = URL(fileURLWithPath: url.path + suffix)
        if let data = try? Data(contentsOf: file) { all.append(data) }
    }
    return all
}

extension EstatePreferenceTableTests {
    @Test("full database and row encryption never store the plain value; plaintext does")
    func protectionByMode() async throws {
        for (encryption, sealed) in [(EstateEncryptionConfig(.fullDatabase), true),
                                     (EstateEncryptionConfig(.rowEncryption), true),
                                     (EstateEncryptionConfig.plaintext, false)] {
            let dir = try freshDirectory()
            defer { try? FileManager.default.removeItem(at: dir) }
            let url = dir.appendingPathComponent("estate.db")
            let storage = try sqliteStorage(encryption, at: url)
            let table = EstatePreferenceTable(storage: storage)
            _ = try await table.setJevJudge(judge: nil, key: cannedKey, clearKey: false, allowPlaintextKey: !sealed,
                                            now: fixedNow)
            #expect(try await table.value(.jevJudgeKey) == cannedKey, "\(encryption.mode)")
            await storage.close()
            let holdsPlain = try storedBytes(of: url).range(of: Data(cannedKey.utf8)) != nil
            #expect(holdsPlain == !sealed, "\(encryption.mode): plain value at rest = \(holdsPlain)")
        }
    }

    @Test("an encrypted estate opened without its key refuses; it is never read or written plaintext")
    func neverDowngrades() async throws {
        let dir = try freshDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("estate.db")
        let encrypted = try sqliteStorage(EstateEncryptionConfig(.fullDatabase), at: url)
        _ = try await EstatePreferenceTable(storage: encrypted)
            .setJevJudge(judge: nil, key: cannedKey, clearKey: false, allowPlaintextKey: false, now: fixedNow)
        await encrypted.close()
        let before = try Data(contentsOf: url)

        var refused = false
        do {
            let plain = try sqliteStorage(.plaintext, at: url)
            let table = EstatePreferenceTable(storage: plain)
            do {
                _ = try await table.values()
                try await table.set(.recallEffort, to: "high", now: fixedNow)
            } catch { refused = true }
            await plain.close()
        } catch { refused = true }
        #expect(refused)
        #expect(try storedBytes(of: url).range(of: Data(cannedKey.utf8)) == nil)
        #expect(try Data(contentsOf: url) == before, "the encrypted file is left as it was")
    }

    @Test("a key on a plaintext estate is refused without the opt-in and stored with it; an encrypted one needs none")
    func plaintextKeyNeedsOptIn() async throws {
        let memory = EstatePreferenceTable(storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        #expect(memory.storesInClear)
        for (encryption, inClear) in [(EstateEncryptionConfig.plaintext, true),
                                      (EstateEncryptionConfig.off, true),
                                      (EstateEncryptionConfig(.rowEncryption), false),
                                      (EstateEncryptionConfig(.fullDatabase), false)] {
            let dir = try freshDirectory()
            defer { try? FileManager.default.removeItem(at: dir) }
            let storage = try sqliteStorage(encryption, at: dir.appendingPathComponent("estate.db"))
            let table = EstatePreferenceTable(storage: storage)
            // A real estate carries PersistenceKit's migrations ledger; a bare
            // fixture file gets it from `ensure()`.
            try await table.ensure()
            #expect(table.storesInClear == inClear, "\(encryption.mode)")
            if inClear {
                do {
                    _ = try await table.setJevJudge(judge: "on", key: cannedKey, clearKey: false, allowPlaintextKey: false, now: fixedNow)
                    Issue.record("a plaintext key without the opt-in must be refused")
                } catch let error as JevJudgeSettingError {
                    #expect(error == .plaintextKeyRefused)
                    #expect(error.description.contains("--allow-plaintext-key"))
                    #expect(!error.description.contains(cannedKey))
                }
                // Nothing written, the switch included, and nothing audited.
                #expect(try await table.values().isEmpty)
                #expect(try await auditEvents(storage).isEmpty)
            }
            _ = try await table.setJevJudge(judge: "on", key: cannedKey, clearKey: false, allowPlaintextKey: inClear, now: fixedNow)
            #expect(try await table.value(.jevJudgeKey) == cannedKey, "\(encryption.mode)")
            // The switch and a clear never need the opt-in.
            _ = try await table.setJevJudge(judge: "off", key: nil, clearKey: true, allowPlaintextKey: false, now: fixedNow)
            #expect(try await table.value(.jevJudgeKey) == nil)
            await storage.close()
        }
    }
}
