import Foundation
import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations
import PersistenceKitSchemaMigrations
import Testing

@Suite(.scratchDirectory)
struct EstateManifestRefreshCurrentTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let encryption: EstateManifest.Encryption
        var declaration: EstateManifest.Encryption?
        var admission: SchemaUpgradeAdmission?
        var kind: EstateRecordKind = .registered
        var database: Data?
        var manifest: String?
        let expected: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>
        var created = "2026-09-08T00:00:00Z"
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite) && !MOOTX01_HARNESS_KEYFILE
    // Pending encryption needs only a presence probe, never a read or mutation of key bytes.
    private struct HeldKey: GLKEstateKeyCustody {
        enum UnexpectedAccess: Error { case keyBytes }
        func keyItemExists(account: String, accessGroup: String?) -> Bool { true }
        func probeExistingKey(account: String, accessGroup: String?) throws -> Data? { throw UnexpectedAccess.keyBytes }
        func loadExistingKey(account: String, accessGroup: String?) throws -> Data? { throw UnexpectedAccess.keyBytes }
        func loadKey(account: String, accessGroup: String?) throws -> Data { throw UnexpectedAccess.keyBytes }
        func createFirstKey(account: String, accessGroup: String?) throws -> Data { throw UnexpectedAccess.keyBytes }
        func storeKey(_ key: Data, account: String, accessGroup: String?) throws { throw UnexpectedAccess.keyBytes }
        func deleteKey(account: String, accessGroup: String?) throws { throw UnexpectedAccess.keyBytes }
    }

    @Test(arguments: [EstateManifest.Encryption.encrypted, .plaintext])
    func pendingWithoutDeclarationWritesNothing(_ requested: EstateManifest.Encryption) throws {
        let record = EstateRecord(name: "scratch", directory: TestScratch.directory
            .appendingPathComponent("scratch", isDirectory: true), kind: .registered)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try Data("SQLite format 3\u{0} and a body".utf8).write(to: record.databaseURL)
        let outcome = try EstateManifestRefresh.refreshPosture(
            estate: record, format: .current, encryption: requested, declaration: nil,
            now: Date(timeIntervalSince1970: 1_788_825_600), custody: HeldKey())
        #expect(outcome == .pending)
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
    }
    #endif

    @Test(arguments: [
        Row(testDescription: "install, plaintext", encryption: .plaintext, expected: .success(.plaintext)),
        Row(testDescription: "install, off", encryption: .off, expected: .success(.off)),
        Row(testDescription: "install, encrypted", encryption: .encrypted, expected: .success(.encrypted)),
        Row(testDescription: "empty registered database, encrypted", encryption: .encrypted,
            admission: mintSchemaUpgradeAdmission(), database: Data(), expected: .success(.encrypted)),
        Row(testDescription: "admitted upgrade, encrypted", encryption: .encrypted,
            admission: mintSchemaUpgradeAdmission(), expected: .success(.encrypted)),
        Row(testDescription: "declared off is kept", encryption: .encrypted, declaration: .off,
            expected: .success(.off)),
        Row(testDescription: "declared plaintext, ciphertext file", encryption: .encrypted, declaration: .plaintext,
            admission: mintSchemaUpgradeAdmission(), database: Data(repeating: 0xA7, count: 4096),
            expected: .failure(.plaintextRequestedOnNonPlaintextFile)),
        Row(testDescription: "plaintext request, ciphertext file", encryption: .plaintext, declaration: .plaintext,
            admission: mintSchemaUpgradeAdmission(), database: Data(repeating: 0xA7, count: 4096),
            expected: .failure(.plaintextRequestedOnNonPlaintextFile)),
        Row(testDescription: "transient, absent declaration", encryption: .encrypted, kind: .transient,
            expected: .success(.off)),
        Row(testDescription: "transient, off declaration", encryption: .plaintext, declaration: .off, kind: .transient,
            expected: .success(.off)),
        Row(testDescription: "transient, plaintext declaration", encryption: .encrypted, declaration: .plaintext, kind: .transient,
            expected: .success(.off)),
        Row(testDescription: "transient, encrypted declaration refused", encryption: .encrypted, declaration: .encrypted,
            kind: .transient, expected: .failure(.encryptedDeclaredOnTransientEstate)),
        Row(testDescription: "zero-length manifest is created over", encryption: .plaintext, manifest: "",
            expected: .success(.plaintext)),
        Row(testDescription: "changed encryption keeps the creation date", encryption: .encrypted,
            manifest: #"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2020-01-01T00:00:00Z"}"#,
            expected: .success(.encrypted), created: "2020-01-01T00:00:00Z"),
    ])
    func refreshCurrentWritesTheWord(_ row: Row) throws {
        let record = EstateRecord(name: "scratch", directory: TestScratch.directory
            .appendingPathComponent("scratch", isDirectory: true), kind: row.kind)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try row.database?.write(to: record.databaseURL)
        try row.manifest?.write(to: record.manifestURL, atomically: true, encoding: .utf8)
        func refresh(at seconds: TimeInterval) throws -> ManifestRefreshOutcome {
            try EstateManifestRefresh.refreshCurrent(
                estate: record, encryption: row.encryption, declaration: row.declaration,
                admission: row.admission, now: Date(timeIntervalSince1970: seconds))
        }
        switch row.expected {
        case let .failure(mismatch):
            #expect(throws: mismatch) { try refresh(at: 1_788_825_600) }
            #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
            if row.kind == .transient {
                #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
            }
        case let .success(encryption):
            #expect(try refresh(at: 1_788_825_600) == .written)
            #expect(try EstateCatalog.readManifest(of: record) == EstateManifest(
                name: "scratch", schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
                encryption: encryption, created: row.created))
            let bytes = try Data(contentsOf: record.manifestURL)
            #expect(try refresh(at: 1_788_912_000) == .alreadyMatched)
            #expect(try Data(contentsOf: record.manifestURL) == bytes)
        }
    }
}
