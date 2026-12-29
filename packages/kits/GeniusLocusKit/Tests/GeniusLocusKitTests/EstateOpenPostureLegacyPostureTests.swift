import Foundation
import Testing
@testable import GeniusLocusKit

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication) && canImport(PersistenceKitSQLite) && !MOOTX01_HARNESS_KEYFILE
private let keyHeldText = "the legacy estate's database file is absent or empty, but a key is held for it. The legacy estate is left where it is and no new key is minted: restore the legacy database file before the estate is opened."

struct LegacyPostureRow: Sendable, CustomTestStringConvertible {
    let testDescription: String
    let contents: Data?
    let keyHeld: Bool
    let declared: EstateManifest.Encryption
    let expected: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>
    let text: String?

    init(_ name: String, _ contents: Data?, key: Bool, _ declared: EstateManifest.Encryption,
         _ expected: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>, _ text: String? = nil) {
        testDescription = name
        self.contents = contents
        keyHeld = key
        self.declared = declared
        self.expected = expected
        self.text = text
    }

    static let table: [LegacyPostureRow] = [
        .init("absent, key held, encrypted", nil, key: true, .encrypted,
              .failure(.keyHeldForAbsentLegacyDatabase), keyHeldText),
        .init("empty, key held, plaintext", Data(), key: true, .plaintext,
              .failure(.keyHeldForAbsentLegacyDatabase), keyHeldText),
        .init("absent, key held, off", nil, key: true, .off, .failure(.keyHeldForAbsentLegacyDatabase), keyHeldText),
        .init("absent, no key, encrypted", nil, key: false, .encrypted, .success(.encrypted)),
        .init("empty, no key, plaintext", Data(), key: false, .plaintext, .success(.plaintext)),
        .init("plaintext, key held, encrypted", plaintextFile, key: true, .encrypted, .success(.encrypted)),
        .init("plaintext, no key, encrypted", plaintextFile, key: false, .encrypted,
              .failure(.encryptedRequestedOnPlaintextFile), encryptedOnPlaintextText),
        .init("ciphertext, no key, plaintext", ciphertextFile, key: false, .plaintext,
              .failure(.plaintextRequestedOnNonPlaintextFile), plaintextOnCiphertextText),
        .init("ciphertext, key held, encrypted", ciphertextFile, key: true, .encrypted, .success(.encrypted)),
        .init("ciphertext, no key, off", ciphertextFile, key: false, .off, .success(.off)),
    ]
}

@Suite("EstateOpenPosture: the legacy database is checked before relocation", .scratchDirectory)
struct EstateOpenPostureLegacyPostureTests {

    @Test("A legacy database is admitted or refused by file state, key and declaration", arguments: LegacyPostureRow.table)
    func requireLegacyPostureTable(row: LegacyPostureRow) throws {
        let (record, custody) = try requestedPostureEstate(contents: row.contents, keyHeld: row.keyHeld)
        let outcome: Result<EstateManifest.Encryption, EstateOpenPosture.PostureMismatch>
        do {
            outcome = .success(try EstateOpenPosture.requireLegacyPosture(
                declared: row.declared, databaseURL: record.databaseURL, custody: custody))
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            outcome = .failure(mismatch)
            #expect(String(describing: mismatch) == row.text)
        }
        #expect(outcome == row.expected)
        // The scratch directory holds the database file or nothing, before and after the call.
        #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.path)
            == (row.contents == nil ? [] : ["estate.sqlite"]))
        #expect(FileManager.default.contents(atPath: record.databaseURL.path) == row.contents)
    }
}
#endif
