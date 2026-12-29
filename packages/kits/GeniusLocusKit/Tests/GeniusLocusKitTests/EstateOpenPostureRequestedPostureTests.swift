import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication) && canImport(PersistenceKitSQLite) && !MOOTX01_HARNESS_KEYFILE
@Suite("EstateOpenPosture: the requested posture is checked against the file and the key", .scratchDirectory)
struct EstateOpenPostureRequestedPostureTests {

    @Test("A request is admitted or refused by file state and key", arguments: RequestedPostureRow.table)
    func requestedPostureTable(row: RequestedPostureRow) throws {
        let (record, custody) = try requestedPostureEstate(contents: row.contents, keyHeld: row.keyHeld,
                                                          declaration: row.declaration)
        let outcome: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>
        do {
            outcome = .success(try EstateOpenPosture.requireRequestedPosture(row.request, for: record, custody: custody))
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            outcome = .failure(mismatch)
            #expect(String(describing: mismatch) == row.text)
        }
        #expect(outcome == row.expected)
        if row.contents == nil || row.contents?.isEmpty == true {
            #expect(custody.calls == 0)
        }
    }

    @Test("A declared posture is admitted or refused by file state and key", arguments: RequestedPostureRow.table)
    func declaredPostureTable(row: RequestedPostureRow) throws {
        let (record, custody) = try requestedPostureEstate(contents: row.contents, keyHeld: row.keyHeld,
                                                          declaration: row.declaration)
        let declared = EstateOpenPosture.declaredEncryption(for: row.request)
        switch row.expected {
        case .success(let posture):
            #expect(try EstateOpenPosture.requireRequestedPosture(declared: declared, for: record, custody: custody) == posture)
        case .failure(let mismatch):
            #expect(throws: mismatch) {
                try EstateOpenPosture.requireRequestedPosture(declared: declared, for: record, custody: custody)
            }
            #expect(String(describing: mismatch) == row.text)
        }
        if row.contents == nil || row.contents?.isEmpty == true {
            #expect(custody.calls == 0)
        }
    }

    @Test("Off is never refused and reads no key", arguments: [
        (ciphertextFile, true), (nil, false), (plaintextFile, false), (Data(), true),
    ] as [(Data?, Bool)])
    func offIsNeverRefused(contents: Data?, keyHeld: Bool) throws {
        let (record, custody) = try requestedPostureEstate(contents: contents, keyHeld: keyHeld)
        #expect(try EstateOpenPosture.requireRequestedPosture(.off, for: record, custody: custody) == .off)
        #expect(try EstateOpenPosture.requireRequestedPosture(declared: .off, for: record, custody: custody) == .off)
        #expect(custody.calls == 0)
    }

    @Test("A transient record refuses encrypted and admits plaintext without reading a key", arguments: [
        (EstateManifest.Encryption.encrypted, Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>.failure(.encryptedDeclaredOnTransientEstate)),
        (.plaintext, .success(.plaintext)),
    ])
    func transientRequestedPosture(declared: EstateManifest.Encryption,
                                   expected: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>) throws {
        let (record, custody) = try requestedPostureEstate(kind: .transient, contents: ciphertextFile, keyHeld: true)
        let actual: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>
        do {
            actual = .success(try EstateOpenPosture.requireRequestedPosture(declared: declared, for: record, custody: custody))
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            actual = .failure(mismatch)
        }
        #expect(actual == expected)
        #expect(custody.calls == 0)
    }

    @Test("New posture mismatch descriptions", arguments: [
        (EstateOpenPosture.PostureMismatch.encryptedDeclaredOnTransientEstate,
         "the estate's manifest declares an encrypted estate, but the estate is transient: a transient estate carries no key and is never encrypted. Nothing was created or written: open it as a registered estate."),
        (.encryptedEstateKeyMissing,
         "the estate's manifest declares a plaintext estate over an encrypted database file, and the estate's key is not held, so the encrypted posture cannot be recorded. Nothing was written: restore the estate's key, then run mootx01 upgrade again."),
    ])
    func postureMismatchDescription(mismatch: EstateOpenPosture.PostureMismatch, text: String) {
        #expect(mismatch.description == text)
    }

    @Test("A transient encrypted declaration refuses a key before custody")
    func transientEncryptedDeclarationRefusesKey() throws {
        let (record, custody) = try requestedPostureEstate(kind: .transient, contents: nil, keyHeld: false,
                                                          declaration: .encrypted)
        do {
            _ = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
            Issue.record("expected encryptedEstateKeyMissing")
        } catch EstateOpenPosture.Error.encryptedEstateKeyMissing(let url, let underlying) {
            #expect(url == record.databaseURL)
            #expect(underlying == "transient estates cannot hold a Keychain key; only a registered estate may be encrypted")
        }
        #expect(custody.calls == 0)
        #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
    }

    @Test("Contradictory declaration descriptions", arguments: [
        (EstateManifest.Encryption.plaintext, "the estate file at /estate/estate.sqlite is encrypted, but its manifest declares plaintext. Nothing was opened, created or written. Run mootx01 upgrade to record the estate's encrypted posture in its manifest."),
        (.off, "the estate file at /estate/estate.sqlite is encrypted, but its manifest declares off. Nothing was opened, created or written. Run mootx01 upgrade to record the estate's encrypted posture in its manifest."),
    ])
    func contradictoryDeclarationDescription(declared: EstateManifest.Encryption, text: String) {
        let error = EstateOpenPosture.Error.declarationContradictsEncryptedFile(
            databaseURL: URL(fileURLWithPath: "/estate/estate.sqlite"), declared: declared)
        #expect(error.description == text)
    }

    @Test("A non-SQLite backend is not checked")
    func nonSqliteBackendIsSkipped() throws {
        // A SQLite record over this file refuses the plaintext request.
        let (record, custody) = try requestedPostureEstate(contents: ciphertextFile, keyHeld: false,
                                                          backend: .postgresql(connectionString: "postgres://localhost/test"))
        #expect(try EstateOpenPosture.requireRequestedPosture(.plaintext, for: record, custody: custody) == .plaintext)
        #expect(try EstateOpenPosture.requireRequestedPosture(declared: .plaintext, for: record, custody: custody) == .plaintext)
        #expect(custody.calls == 0)
    }
}
#endif
