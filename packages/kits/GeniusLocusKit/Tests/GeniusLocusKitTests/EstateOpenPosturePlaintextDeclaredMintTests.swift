import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication)
import PersistenceKitSQLite

@Suite("EstateOpenPosture: first key and encryption declarations", .serialized, .scratchDirectory)
struct EstateOpenPosturePlaintextDeclaredMintTests {
    enum Row: CaseIterable, Sendable {
        case encryptedManifest, plaintextManifest, noManifest, explicitPlaintextURL, zeroLengthManifest
        case ciphertextWithPlaintextManifest
    }

    private func writeManifest(_ encryption: EstateManifest.Encryption, to record: EstateRecord) throws {
        try EstateCatalog.writeManifest(EstateManifest(name: record.name, schemaVersion: 1, formatVersion: .current,
                                                       encryption: encryption, created: "2026-10-18T00:00:00Z"), to: record)
    }

    @Test
    func symlinkedZeroLengthManifestIsRefused() throws {
        let directory = TestScratch.directory
        let record = EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .registered)
        let target = directory.appendingPathComponent("empty.json")
        try Data().write(to: target)
        try FileManager.default.createSymbolicLink(at: record.manifestURL, withDestinationURL: target)
        #expect(!EstateCatalog.manifestIsEmpty(record))
        let error = #expect(throws: EstateOpenPosture.Error.self) {
            _ = try EstateOpenPosture.manifestEncryption(record)
        }
        guard case .manifestRefused? = error else {
            Issue.record("Expected manifestRefused, got \(String(describing: error))")
            return
        }
    }

    @Test(arguments: Row.allCases)
    func provideNewEstateKeyRespectsTheOnDiskDeclaration(_ row: Row) throws {
        let directory = TestScratch.directory
        let record = EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .registered)
        let url = record.databaseURL
        let account = KeychainKeyStore.estateAccount(for: url)
        let custody = RecordingEstateCustody()
        try #require(EstateOpenPosture.fileState(at: url) == .absent)

        switch row {
        case .encryptedManifest:
            try writeManifest(.encrypted, to: record)
            let error = #expect(throws: EstateOpenPosture.Error.self) {
                _ = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
            }
            #expect(custody.backing.itemCount(account: account) == 0)
            guard case .encryptedManifestWithoutKey? = error else {
                Issue.record("Expected encryptedManifestWithoutKey, got \(String(describing: error))")
                return
            }
        case .ciphertextWithPlaintextManifest:
            try writeManifest(.plaintext, to: record)
            try Data(repeating: 0xA7, count: 4096).write(to: url)
            let key = Data(repeating: 42, count: 32)
            try custody.backing.storeKey(key, account: account, accessGroup: nil)
            let provided = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
            #expect(provided.origin == .existing)
            #expect(provided.key == key)
        case .plaintextManifest, .explicitPlaintextURL:
            if row == .plaintextManifest { try writeManifest(.plaintext, to: record) }
            let error = #expect(throws: EstateOpenPosture.Error.self) {
                if row == .explicitPlaintextURL {
                    _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: url, manifest: .plaintext, custody: custody)
                } else {
                    _ = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
                }
            }
            #expect(error?.description == "the estate at \(url.path) declares plaintext in its estate.json: it has no key, and none is made for it")
            #expect(custody.calls == 0)
            #expect(custody.backing.itemCount(account: account) == 0)
            guard case .plaintextDeclared(let refused)? = error else {
                Issue.record("Expected plaintextDeclared, got \(String(describing: error))")
                return
            }
            #expect(refused.path == url.path)
        case .noManifest, .zeroLengthManifest:
            if row == .zeroLengthManifest { try Data().write(to: record.manifestURL) }
            let provided = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
            #expect(provided.origin == .minted)
            #expect(provided.key.count == 32)
            #expect(custody.backing.itemCount(account: account) == 1)
            #expect(try EstateOpenPosture.manifestEncryption(record) == nil)
        }
    }
}
#endif
