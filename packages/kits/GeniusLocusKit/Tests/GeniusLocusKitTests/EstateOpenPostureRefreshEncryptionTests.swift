import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication) && canImport(PersistenceKitSQLite) && !MOOTX01_HARNESS_KEYFILE
@Suite("EstateOpenPosture: the encryption a manifest refresh records", .scratchDirectory)
struct EstateOpenPostureRefreshEncryptionTests {

    @Test("Refresh refuses mismatches, keeps pending declarations and otherwise records the request", arguments: [
        ("encrypted request, plaintext, no key", encryptedRequest, plaintextFile, false, nil, .success(.encrypted)),
        ("plaintext request, ciphertext, no key", .plaintext, ciphertextFile, false, nil,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("plaintext request, ciphertext, manifest encrypted", .plaintext, ciphertextFile, false, .encrypted,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, no manifest", .off, ciphertextFile, false, nil,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, manifest encrypted", .off, ciphertextFile, false, .encrypted,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, manifest plaintext", .off, ciphertextFile, false, .plaintext,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, manifest off", .off, ciphertextFile, false, .off,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("plaintext request, plaintext, no key", .plaintext, plaintextFile, false, nil, .success(.plaintext)),
        ("plaintext request, pending, manifest encrypted", .plaintext, plaintextFile, true, .encrypted, .success(.encrypted)),
        ("encrypted request, pending, manifest plaintext", encryptedRequest, plaintextFile, true, .plaintext, .success(.plaintext)),
        ("encrypted request, pending, no manifest", encryptedRequest, plaintextFile, true, nil, .success(nil)),
        ("plaintext request, pending, no manifest", .plaintext, plaintextFile, true, nil, .success(nil)),
        ("plaintext request, no key, manifest encrypted", .plaintext, plaintextFile, false, .encrypted,
         .failure(.encryptedRequestedOnPlaintextFile)),
        ("encrypted request, no key, manifest encrypted", encryptedRequest, plaintextFile, false, .encrypted,
         .failure(.encryptedRequestedOnPlaintextFile)),
        ("plaintext request, ciphertext, manifest plaintext", .plaintext, ciphertextFile, false, .plaintext,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, plaintext declaration, key held", encryptedRequest, ciphertextFile, true, .plaintext,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, plaintext declaration, key missing", encryptedRequest, ciphertextFile, false, .plaintext,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, off declaration, key held", encryptedRequest, ciphertextFile, true, .off,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, off declaration, key missing", encryptedRequest, ciphertextFile, false, .off,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, no manifest", encryptedRequest, ciphertextFile, true, nil, .success(.encrypted)),
        ("off request, plaintext file and key, manifest encrypted", .off, plaintextFile, true, .encrypted, .success(.off)),
        ("plaintext request, ciphertext, manifest off", .plaintext, ciphertextFile, false, .off,
         .failure(.plaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, pending, manifest off", encryptedRequest, plaintextFile, true, .off, .success(.off)),
    ] as [(String, EstateEncryptionConfig, Data, Bool, EstateManifest.Encryption?,
           Result<EstateManifest.Encryption?, EstateOpenPosture.PostureMismatch>)])
    func refreshEncryptionTable(name: String, requested: EstateEncryptionConfig, contents: Data, keyHeld: Bool,
                                manifest: EstateManifest.Encryption?,
                                expected: Result<EstateManifest.Encryption?, EstateOpenPosture.PostureMismatch>) throws {
        let (record, custody) = try requestedPostureEstate(contents: contents, keyHeld: keyHeld, declaration: manifest)
        let outcome: Result<EstateManifest.Encryption?, EstateOpenPosture.PostureMismatch>
        do {
            outcome = .success(try EstateOpenPosture.refreshEncryption(requested, declaration: manifest,
                                                                      for: record, custody: custody))
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            outcome = .failure(mismatch)
        }
        #expect(outcome == expected, "\(name)")
        #expect(expected != .success(.off) || custody.calls == 0, "\(name)")
        #expect(expected != .failure(.plaintextRequestedOnNonPlaintextFile) || custody.calls == 0, "\(name)")
    }

    @Test("Transient refresh refuses encrypted declarations and otherwise records off", arguments: [
        (EstateManifest.Encryption.encrypted, Optional<EstateManifest.Encryption>.none, Result<EstateManifest.Encryption?, EstateOpenPosture.PostureMismatch>.success(.off)),
        (.plaintext, .off, .success(.off)),
        (.encrypted, .plaintext, .success(.off)),
        (.off, .encrypted, .failure(.encryptedDeclaredOnTransientEstate)),
        (.encrypted, .encrypted, .failure(.encryptedDeclaredOnTransientEstate)),
    ])
    func transientRefresh(requested: EstateManifest.Encryption, declaration: EstateManifest.Encryption?,
                          expected: Result<EstateManifest.Encryption?, EstateOpenPosture.PostureMismatch>) throws {
        let (record, custody) = try requestedPostureEstate(kind: .transient, contents: ciphertextFile, keyHeld: true)
        let actual: Result<EstateManifest.Encryption?, EstateOpenPosture.PostureMismatch>
        do {
            actual = .success(try EstateOpenPosture.refreshEncryption(requested, declaration: declaration,
                                                                      for: record, custody: custody))
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            actual = .failure(mismatch)
        }
        #expect(actual == expected)
        #expect(custody.calls == 0)
    }

    @Test(arguments: [false, true])
    func refreshUsesResolvedDeclarationWithoutManifest(keyHeld: Bool) throws {
        let (record, custody) = try requestedPostureEstate(contents: plaintextFile, keyHeld: keyHeld)
        if keyHeld {
            #expect(try EstateOpenPosture.refreshEncryption(EstateEncryptionConfig.plaintext, declaration: .encrypted,
                                                           for: record, custody: custody) == .encrypted)
        } else {
            #expect(throws: EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile) {
                try EstateOpenPosture.refreshEncryption(EstateEncryptionConfig.plaintext, declaration: .encrypted, for: record, custody: custody)
            }
        }
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
    }
}
#endif
