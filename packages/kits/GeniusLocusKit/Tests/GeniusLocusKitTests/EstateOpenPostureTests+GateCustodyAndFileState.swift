// EstateOpenPostureTests+GateCustodyAndFileState.swift
// EstateOpenPostureTests: the manifest gate, key custody, and file classification (suite declared in EstateOpenPostureTests.swift).

import Foundation
import LocusKitEstateFixture
import MootProductIdentity
import PersistenceKit
import Testing
@testable import GeniusLocusKit
#if canImport(Security)
import Security
import PersistenceKitSQLite
#endif
#if os(macOS) && canImport(LocalAuthentication)
import LocalAuthentication
#endif
import EstateEncryption   // the R-93 guard's MigrationError, and the harness key file the table's harness rows write

extension EstateOpenPostureTests {

    @Test(arguments: [EstateManifest.Encryption.encrypted, .plaintext, nil] as [EstateManifest.Encryption?])
    func resolveReturnsRecordDeclaration(_ declaration: EstateManifest.Encryption?) throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        if declaration == .encrypted {
            _ = try EstateOpenPosture.provideKey(databaseURL: record.databaseURL, manifest: nil, custody: custody)
            try ciphertextBytes(seed: 53).write(to: record.databaseURL)
        } else {
            try plaintextAsideBytes().write(to: record.databaseURL)
        }
        if let declaration { try writeDeclaration(declaration, for: record) }
        #expect(try EstateOpenPosture.resolve(for: record, custody: custody).declaration == declaration)
    }

    @Test("A refused manifest refuses the open with the catalog's error; an absent one does not")
    func refusedManifestRefusesTheOpen() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = EstateRecord(name: "scratch", directory: directory.appendingPathComponent("scratch"), kind: .transient)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        // Absent manifest, absent database: plaintext, nothing refused.
        #expect(try EstateOpenPosture.resolve(for: record, custody: custody).posture == .newPlaintextDeclared)
        // A manifest carrying a redirect key: refused, typed, with the catalog's detail inside.
        try #"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z","path":"/elsewhere"}"#
            .write(to: record.manifestURL, atomically: true, encoding: .utf8)
        var thrown: EstateOpenPosture.Error?
        do { _ = try EstateOpenPosture.resolve(for: record, custody: custody) } catch let e as EstateOpenPosture.Error { thrown = e }
        guard case .manifestRefused(.unreadableEstateManifest(_, let detail))? = thrown, detail.contains("path") else {
            Issue.record("expected manifestRefused with the catalog's detail, got \(String(describing: thrown))"); return
        }
        #expect(thrown?.description.contains("manifest refused") == true)
        // A manifest for another estate: refused too.
        try #"{"fileVersion":1,"name":"other","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#
            .write(to: record.manifestURL, atomically: true, encoding: .utf8)
        thrown = nil
        do { _ = try EstateOpenPosture.resolve(for: record, custody: custody) } catch let e as EstateOpenPosture.Error { thrown = e }
        guard case .manifestRefused? = thrown else { Issue.record("foreign name: \(String(describing: thrown))"); return }
        // A correct manifest declaring plaintext: read.
        try #"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#
            .write(to: record.manifestURL, atomically: true, encoding: .utf8)
        #expect(try EstateOpenPosture.manifestEncryption(record) == .plaintext)
        // No manifest but a symlinked database: refused by the same gate.
        try FileManager.default.removeItem(at: record.manifestURL)
        let elsewhere = directory.appendingPathComponent("elsewhere.sqlite")
        try Data("x".utf8).write(to: elsewhere)
        try FileManager.default.createSymbolicLink(at: record.databaseURL, withDestinationURL: elsewhere)
        thrown = nil
        do { _ = try EstateOpenPosture.resolve(for: record, custody: custody) } catch let e as EstateOpenPosture.Error { thrown = e }
        guard case .manifestRefused? = thrown else { Issue.record("symlink: \(String(describing: thrown))"); return }
    }

    @Test("A registered estate whose directory is a symbolic link is refused by the manifest gate")
    func linkedEstateDirectoryIsRefusedByManifestGate() throws {
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        // The real estate: a valid manifest declaring plaintext, and a regular database file.
        let real = directory.appendingPathComponent("real/work", isDirectory: true)
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
        try Data("x".utf8).write(to: real.appendingPathComponent("estate.sqlite"))
        let realManifest = real.appendingPathComponent("estate.json")
        try #"{"fileVersion":1,"name":"work","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#
            .write(to: realManifest, atomically: true, encoding: .utf8)
        // The registered record names the same estate through a symbolic link.
        let links = directory.appendingPathComponent("links", isDirectory: true)
        try FileManager.default.createDirectory(at: links, withIntermediateDirectories: true)
        let link = links.appendingPathComponent("work", isDirectory: true)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
        let record = EstateRecord(name: "work", directory: link, kind: .registered)
        let expected = "'\(link.standardizedFileURL.path)' is a symbolic link, not an estate directory"

        // With a manifest, the manifest is read through the link, and the catalog's read refuses it.
        var thrown: EstateOpenPosture.Error?
        do { _ = try EstateOpenPosture.manifestEncryption(record) } catch let e as EstateOpenPosture.Error { thrown = e }
        guard case .manifestRefused(.unreadableEstateManifest(_, let withManifest))? = thrown else {
            Issue.record("with a manifest: expected manifestRefused, got \(String(describing: thrown))"); return
        }
        #expect(withManifest == expected)

        // Without a manifest, the posture's own directory check is the only gate.
        // This is the variant that depends on the verifyFilesStayInside call in
        // manifestEncryption: removing that call makes this assertion fail.
        try FileManager.default.removeItem(at: realManifest)
        thrown = nil
        do { _ = try EstateOpenPosture.manifestEncryption(record) } catch let e as EstateOpenPosture.Error { thrown = e }
        guard case .manifestRefused(.unreadableEstateManifest(_, let withoutManifest))? = thrown else {
            Issue.record("without a manifest: expected manifestRefused, got \(String(describing: thrown))"); return
        }
        #expect(withoutManifest == expected)
    }

    // MARK: - Key custody

    @Test("Key round-trips, is idempotent per estate, and differs between estates")
    func keyCustodyRoundTrip() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let one = directory.appendingPathComponent("one.sqlite")
        let two = directory.appendingPathComponent("two.sqlite")


        let first = try EstateOpenPosture.provideKey(databaseURL: one, manifest: nil, custody: custody)
        #expect(first.count == EstateOpenPosture.keyByteCount)
        #expect(first.contains(where: { $0 != 0 }), "an all-zero key would mean random key generation failed")
        // The property that matters most: a second call must return the SAME
        // key, or an estate encrypted with the first would be unopenable.
        #expect(try EstateOpenPosture.provideKey(databaseURL: one, manifest: nil, custody: custody) == first)
        #expect(try EstateOpenPosture.provideKey(databaseURL: two, manifest: nil, custody: custody) != first,
            "keys are scoped per estate path")
    }

    @Test("A returned key is always exactly 32 bytes or the call throws")
    func failsClosedRatherThanFallingBackToPlaintext() throws {
        let custody = InMemoryEstateKeyCustody()
        let hostileURL = URL(fileURLWithPath: "/dev/null/nope/estate.sqlite")

        do {
            let key = try EstateOpenPosture.provideKey(databaseURL: hostileURL, manifest: nil, custody: custody)
            #expect(key.count == EstateOpenPosture.keyByteCount)
        } catch {
            #expect(Bool(true))  // throwing is the correct fail-closed outcome
        }
    }

    @Test("On Apple platforms key custody is compiled in")
    func keyCustodyIsCompiledIn() {
        #if canImport(Security)
        #expect(EstateOpenPosture.isKeyCustodyAvailable,
            "if the Keychain path dropped out of the build every estate would quietly revert to plaintext")
        #endif
    }


    // MARK: - File classification

    @Test("Detection classifies plaintext, absent, empty, ciphertext, truncated and directory paths")
    func fileStateClassification() async throws {
        // The scratch directory, for the reason given in the first test above.
        let manifest = try await TwentyRowEstateFixture.generate(
            at: TestScratch.directory.appendingPathComponent("estate.sqlite"))
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        #expect(EstateOpenPosture.fileState(at: manifest.estateURL) == .plaintext)

        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        #expect(EstateOpenPosture.fileState(at: directory.appendingPathComponent("missing.sqlite")) == .absent)
        let encrypted = directory.appendingPathComponent("encrypted.sqlite")
        try ciphertextBytes(seed: 37).write(to: encrypted)
        #expect(EstateOpenPosture.fileState(at: encrypted) == .ciphertext)
        // A zero-length file holds no data: it classifies as empty, which the
        // posture decision opens as a new estate. A short file that is not
        // zero-length is NOT absent or empty: reporting it so would invite a
        // caller to create over the top of a file it did not understand.
        let empty = directory.appendingPathComponent("empty.sqlite")
        try Data().write(to: empty)
        #expect(EstateOpenPosture.fileState(at: empty) == .empty)
        let short = directory.appendingPathComponent("short.sqlite")
        try Data("SQLite".utf8).write(to: short)
        #expect(EstateOpenPosture.fileState(at: short) == .ciphertext)
        let nested = directory.appendingPathComponent("dir.sqlite", isDirectory: true)
        try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: true)
        #expect(EstateOpenPosture.fileState(at: nested) == .absent)
        #expect(EstateOpenPosture.plaintextSQLiteMagic == TwentyRowEstateFixture.plaintextSQLiteMagic,
            "the fixture and the production detector must share one definition of plaintext")
    }
}
