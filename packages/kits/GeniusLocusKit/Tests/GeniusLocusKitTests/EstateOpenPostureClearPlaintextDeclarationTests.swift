import Foundation
import Testing
@testable import GeniusLocusKit

private let plaintextBytes = Data("SQLite format 3\u{0} and a body".utf8)
private let ciphertextBytes = Data(repeating: 0xA7, count: 4096)
private let mismatchText = "the estate's manifest declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). The declaration is left in place: a plaintext declaration is cleared only over a plaintext or absent database file."

struct ClearDeclarationRow: Sendable, CustomTestStringConvertible {
    let testDescription: String
    let contents: Data?
    let declared: EstateManifest.Encryption?
    let minor: Int
    let marker: Bool
    let expected: Result<Bool, EstateOpenPosture.PostureMismatch>
    let manifestAfter: Bool

    init(_ name: String, _ contents: Data?, _ declared: EstateManifest.Encryption?, minor: Int = 18,
         marker: Bool = false, _ expected: Result<Bool, EstateOpenPosture.PostureMismatch>, manifestAfter: Bool) {
        testDescription = name
        self.contents = contents
        self.declared = declared
        self.minor = minor
        self.marker = marker
        self.expected = expected
        self.manifestAfter = manifestAfter
    }

    static let table: [ClearDeclarationRow] = [
        .init("plaintext file, plaintext declared below 1.19", plaintextBytes, .plaintext, .success(true), manifestAfter: false),
        .init("absent file, plaintext declared below 1.19", nil, .plaintext, .success(true), manifestAfter: false),
        .init("empty file, plaintext declared below 1.19", Data(), .plaintext, .success(false), manifestAfter: true),
        .init("ciphertext file, plaintext declared below 1.19", ciphertextBytes, .plaintext,
              .failure(.plaintextDeclaredOnNonPlaintextFile), manifestAfter: true),
        .init("plaintext file, plaintext declared at 1.19", plaintextBytes, .plaintext, minor: 19,
              .success(false), manifestAfter: true),
        .init("plaintext file, plaintext declared below 1.19, no-encrypt marker", plaintextBytes, .plaintext, marker: true,
              .success(false), manifestAfter: true),
        .init("plaintext file, encrypted declared below 1.19", plaintextBytes, .encrypted, .success(false), manifestAfter: true),
        .init("plaintext file, off declared below 1.19", plaintextBytes, .off, .success(false), manifestAfter: true),
        .init("plaintext file, no manifest", plaintextBytes, nil, .success(false), manifestAfter: false),
    ]
}

extension EstateCatalogTests {

    @Test("A plaintext declaration made without an owner's choice is cleared", arguments: ClearDeclarationRow.table)
    func clearPlaintextDeclarationTable(row: ClearDeclarationRow) throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            try row.contents?.write(to: record.databaseURL)
            if let declared = row.declared {
                try EstateCatalog.writeManifest(
                    EstateManifest(name: "work", schemaVersion: 1,
                                   formatVersion: EstateFormatVersion(major: 1, minor: row.minor),
                                   encryption: declared, created: "2026-09-08T00:00:00Z"), to: record)
            }
            if row.marker { try Data().write(to: record.legacyEncryptionOptOutURL) }

            let outcome: Result<Bool, EstateOpenPosture.PostureMismatch>
            do {
                outcome = .success(try EstateOpenPosture.clearPlaintextDeclaration(of: record, in: catalog))
            } catch let mismatch as EstateOpenPosture.PostureMismatch {
                outcome = .failure(mismatch)
                #expect(String(describing: mismatch) == mismatchText)
            }
            #expect(outcome == row.expected)
            #expect(FileManager.default.fileExists(atPath: record.manifestURL.path) == row.manifestAfter)
            #expect(FileManager.default.contents(atPath: record.databaseURL.path) == row.contents)
        }
    }
}
