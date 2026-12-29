import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication) && canImport(PersistenceKitSQLite) && !MOOTX01_HARNESS_KEYFILE
let plaintextFile = Data("SQLite format 3\u{0} and a body".utf8)
let ciphertextFile = Data(repeating: 0xA7, count: 4096)
let encryptedRequest = EstateEncryptionConfig.fullDatabase(key: Data(repeating: 42, count: 32))

let plaintextOnCiphertextText = "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture."
let encryptedOnPlaintextText = "the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."

struct RequestedPostureRow: Sendable, CustomTestStringConvertible {
    let testDescription: String
    let request: EstateEncryptionConfig
    let contents: Data?
    let keyHeld: Bool
    let declaration: EstateManifest.Encryption?
    let expected: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>
    let text: String?

    init(_ name: String, _ request: EstateEncryptionConfig, _ contents: Data?, key: Bool,
         _ expected: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>, _ text: String? = nil,
         declaration: EstateManifest.Encryption? = nil) {
        testDescription = name
        self.request = request
        self.contents = contents
        keyHeld = key
        self.declaration = declaration
        self.expected = expected
        self.text = text
    }

    static let table: [RequestedPostureRow] = [
        .init("plaintext on plaintext", .plaintext, plaintextFile, key: false, .success(.plaintext)),
        .init("plaintext on ciphertext", .plaintext, ciphertextFile, key: false,
              .failure(.plaintextRequestedOnNonPlaintextFile), plaintextOnCiphertextText),
        .init("encrypted on ciphertext", encryptedRequest, ciphertextFile, key: false, .success(.encrypted)),
        .init("encrypted on plaintext, no key", encryptedRequest, plaintextFile, key: false,
              .failure(.encryptedRequestedOnPlaintextFile), encryptedOnPlaintextText),
        .init("encrypted on plaintext, key", encryptedRequest, plaintextFile, key: true, .success(.encrypted)),
        .init("plaintext on absent, no key", .plaintext, nil, key: false, .success(.plaintext)),
        .init("plaintext on absent, key", .plaintext, nil, key: true, .success(.plaintext)),
        .init("plaintext on absent, key, declared off", .plaintext, nil, key: true, .success(.plaintext), declaration: .off),
        .init("plaintext on absent, key, declared plaintext", .plaintext, nil, key: true, .success(.plaintext),
              declaration: .plaintext),
        .init("plaintext on empty, key", .plaintext, Data(), key: true, .success(.plaintext)),
        .init("encrypted on absent, key", encryptedRequest, nil, key: true, .success(.encrypted)),
        .init("encrypted on absent, no key", encryptedRequest, nil, key: false, .success(.encrypted)),
        .init("encrypted on empty, no key", encryptedRequest, Data(), key: false, .success(.encrypted)),
        .init("row encryption on ciphertext", EstateEncryptionConfig(.rowEncryption), ciphertextFile, key: false,
              .success(.encrypted)),
    ]
}

func requestedPostureEstate(kind: EstateRecordKind = .registered, contents: Data?, keyHeld: Bool,
                            declaration: EstateManifest.Encryption? = nil,
                            backend: EstateBackend = .sqlite) throws -> (record: EstateRecord, custody: RecordingEstateCustody) {
    let directory = TestScratch.directory
    let record = EstateRecord(name: directory.lastPathComponent, directory: directory, kind: kind, backend: backend)
    let custody = RecordingEstateCustody()
    if keyHeld {
        try custody.backing.storeKey(Data(repeating: 42, count: 32),
                                     account: KeychainKeyStore.estateAccount(for: record.databaseURL), accessGroup: nil)
    }
    try contents?.write(to: record.databaseURL)
    if let declaration {
        try EstateCatalog.writeManifest(EstateManifest(name: record.name, schemaVersion: 1, formatVersion: .current,
                                                        encryption: declaration, created: "2026-09-08T00:00:00Z"), to: record)
    }
    return (record, custody)
}
#endif
