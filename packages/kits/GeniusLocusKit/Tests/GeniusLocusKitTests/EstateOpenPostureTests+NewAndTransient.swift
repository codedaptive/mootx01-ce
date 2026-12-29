// EstateOpenPostureTests+NewAndTransient.swift
// EstateOpenPostureTests: new estates, the manifest plaintext declaration, and transient estates (suite declared in EstateOpenPostureTests.swift).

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

    // MARK: - New estate path

    @Test("A registered new estate with no key gets its first key")
    func registeredNewEstateCreatesItsFirstKey() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        #expect(throws: (any Error).self, "test premise: no key yet") {
            _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
        }
        let resolved = try EstateOpenPosture.resolve(
            databaseURL: databaseURL, registered: true, manifest: nil, custody: custody)
        #expect(resolved.posture == .newEncrypted)
        let first = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
        #expect(first.count == EstateOpenPosture.keyByteCount, "the first key was created and stored")
        #expect(try EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil, custody: custody) == first,
                "a second call loads the key it made; it never makes another")
    }

    @Test("An absent registered estate resolves to the new-encrypted posture")
    func absentEstateResolvesToNewEncrypted() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)

        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .absent, "test premise")

        let resolved = try EstateOpenPosture.resolve(for: record, custody: custody)
        #expect(resolved.posture == .newEncrypted,
            "a first run must provision a key and create the estate ENCRYPTED")
        #expect(resolved.encryption.mode == .fullDatabase)
    }

    @Test("A newly created estate is ciphertext on disk and reopens under the same key")
    func newEstateIsCiphertextAndReopens() async throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)


        let first = try EstateOpenPosture.resolve(for: record, custody: custody)
        #expect(first.posture == .newEncrypted)

        _ = try await drawerCount(of: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0),
            encryptionConfig: first.encryption), now: fixedReferenceTime)
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .ciphertext,
            "a newly created encrypted estate must not carry the plaintext SQLite header")

        let second = try EstateOpenPosture.resolve(for: record, custody: custody)
        #expect(second.posture == .existingEncrypted, "the second open must recognise the file as encrypted")
        let reopened = try await drawerCount(of: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0),
            encryptionConfig: second.encryption), now: fixedReferenceTime)
        #expect(reopened == 0, "the encrypted estate must reopen with the resolved key")
    }

    // MARK: - The manifest's plaintext declaration

    @Test("A record whose manifest declares plaintext is created plaintext")
    func declaredPlaintextRecordIsCreatedPlaintext() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try EstateCatalog.writeManifest(EstateManifest(
            name: record.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: .plaintext, created: "2026-09-08T00:00:00Z"), to: record)

        let resolved = try EstateOpenPosture.resolve(for: record, custody: custody)
        #expect(resolved.posture == .newPlaintextDeclared)
        guard case .plaintext = resolved.encryption.mode else { Issue.record("expected plaintext"); return }
        _ = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0),
            encryptionConfig: resolved.encryption))
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .plaintext)
    }

    @Test("The declaration never re-postures an estate that already exists")
    func declarationNeverRePosturesAnExistingEstate() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")
        let created = try EstateOpenPosture.resolve(databaseURL: databaseURL, registered: true, manifest: .plaintext, custody: custody)
        _ = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: databaseURL, busyTimeout: 5.0),
            encryptionConfig: created.encryption))
        // Reopen with the declaration flipped: the file's posture wins.
        let reopened = try EstateOpenPosture.resolve(databaseURL: databaseURL, registered: true, manifest: nil, custody: custody)
        #expect(reopened.posture == .existingPlaintext)
    }

    // MARK: - Transient estates never touch the Keychain

    @Test("A transient estate opens plaintext whatever the declaration, and refuses ciphertext with or without a key")
    func transientEstateIsPlaintextOnly() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = EstateRecord(name: "scratch", directory: directory.appendingPathComponent("scratch"), kind: .transient)
        let absent = try EstateOpenPosture.resolve(for: record, custody: custody)
        #expect(absent.posture == .newPlaintextDeclared)
        guard case .plaintext = absent.encryption.mode else { Issue.record("expected plaintext"); return }
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try Data(repeating: 0x42, count: 64).write(to: record.databaseURL)   // not a SQLite header
        #expect(throws: EstateOpenPosture.Error.self) {
            _ = try EstateOpenPosture.resolve(for: record, custody: custody)
        }
        // The row the ports once decided differently: a key exists for the
        // path, and the transient record still may not use it. The Rust twin
        // refuses a `db.key` beside a transient ciphertext file the same way.
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }

        // The key is created while no ciphertext is at the path (`provideKey`
        // never creates one over an encrypted file), then the bytes go back.
        let ciphertext = try Data(contentsOf: record.databaseURL)
        try FileManager.default.removeItem(at: record.databaseURL)
        _ = try EstateOpenPosture.provideKey(databaseURL: record.databaseURL, manifest: nil, custody: custody)
        try ciphertext.write(to: record.databaseURL)
        #expect(throws: EstateOpenPosture.Error.self) {
            _ = try EstateOpenPosture.resolve(for: record, custody: custody)
        }
    }
}
