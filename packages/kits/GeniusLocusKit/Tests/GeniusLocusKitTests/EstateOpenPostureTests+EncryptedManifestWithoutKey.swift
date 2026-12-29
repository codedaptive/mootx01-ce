// EstateOpenPostureTests+EncryptedManifestWithoutKey.swift
// EstateOpenPostureTests: the encrypted manifest without a key refusal (suite declared in EstateOpenPostureTests.swift).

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

    // MARK: - The encrypted manifest without a key (install-key-repair item 4)
    //
    // An estate damaged by the old manifest-first create order: its own estate.json
    // declares encrypted, its file is absent or empty, and no custody key exists for
    // the path. The open refuses it with the shared encryptedManifestWithoutKey text
    // and writes nothing: no key, no file, manifest bytes unchanged. These tests build
    // that shape directly, with the catalog's writer and never InstallCommand, so they
    // do not depend on the order the install writes in.

    @Test("An encrypted manifest beside an absent estate file, with no key, is refused and creates nothing")
    func encryptedManifestWithoutKeyRefusesAnAbsentFile() throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the encrypted-manifest refusal over in-memory custody", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)

        try writeDeclaration(.encrypted, for: record)
        let manifestBytes = try Data(contentsOf: record.manifestURL)
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .absent, "premise: no estate file")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "premise: no key was ever made for the path")

        let text = thrownDescription(for: record) {
            let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
            return "opened as \(resolved.posture)"
        }
        #expect(text.contains("no key was ever made for it"), "the refusal names the cause: \(text)")
        #expect(text.contains("created manifest-first"), "the refusal names the order that damaged it: \(text)")
        #expect(text == encryptedManifestWithoutKeyText(for: record), "the refusal is the shared text")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "no custody item was made for the refused path")
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .absent, "no estate file was created")
        #expect(try Data(contentsOf: record.manifestURL) == manifestBytes, "the manifest bytes are unchanged")
    }

    @Test("An encrypted manifest beside an empty estate file, with no key, is refused and leaves the file as it is")
    func encryptedManifestWithoutKeyRefusesAnEmptyFile() throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the empty-file encrypted-manifest refusal over in-memory custody", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)

        try writeDeclaration(.encrypted, for: record)
        try Data().write(to: record.databaseURL)
        let manifestBytes = try Data(contentsOf: record.manifestURL)
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .empty, "premise: a zero-length estate file")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "premise: no key was ever made for the path")

        let text = thrownDescription(for: record) {
            let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
            return "opened as \(resolved.posture)"
        }
        #expect(text.contains("no key was ever made for it"), "the refusal names the cause: \(text)")
        #expect(text.contains("created manifest-first"), "the refusal names the order that damaged it: \(text)")
        #expect(text == encryptedManifestWithoutKeyText(for: record), "the refusal is the shared text")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "no custody item was made for the refused path")
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .empty, "the zero-length file is left as it was")
        #expect(try Data(contentsOf: record.manifestURL) == manifestBytes, "the manifest bytes are unchanged")
    }

    @Test("provideKeyWithOrigin(for:) refuses an encrypted-manifest estate with the same text and mints no key")
    func encryptedManifestWithoutKeyRefusesTheProvideEntry() throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the provide-entry refusal over in-memory custody", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)

        try writeDeclaration(.encrypted, for: record)
        let manifestBytes = try Data(contentsOf: record.manifestURL)
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .absent, "premise: no estate file")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "premise: no key was ever made for the path")

        let text = thrownDescription(for: record) {
            let provided = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
            return "provided a key, origin \(provided.origin)"
        }
        #expect(text.contains("no key was ever made for it"), "the refusal names the cause: \(text)")
        #expect(text == encryptedManifestWithoutKeyText(for: record), "the refusal is the shared text")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "no key was minted for the refused path")
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .absent, "no estate file was created")
        #expect(try Data(contentsOf: record.manifestURL) == manifestBytes, "the manifest bytes are unchanged")
    }

    @Test("A fresh create with no manifest yet still mints its first key and resolves encrypted")
    func freshCreateWithNoManifestStillMints() throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the fresh-create mint over in-memory custody", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)

        // The db create order: the key is provided before the manifest is written, so
        // the first resolve sees no manifest at all.
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path),
                "premise: no manifest exists yet at the first resolve")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "premise: no key yet")

        let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(resolved.posture == .newEncrypted, "a fresh create with no manifest resolves encrypted")
        #expect(resolved.keyOrigin == .minted, "the create mints the estate's first key")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 1, "exactly one key item was made")
    }

    @Test("An encrypted manifest with its custody key already present resolves encrypted, finds the key, and leaves it untouched")
    func encryptedManifestWithKeyAdoptsTheKey() throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the encrypted-manifest key adoption over in-memory custody", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)

        let key = try EstateOpenPosture.provideKey(databaseURL: record.databaseURL, manifest: nil, custody: custody)
        try writeDeclaration(.encrypted, for: record)

        let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(resolved.posture == .newEncrypted, "an encrypted manifest whose key is held adopts that key")
        #expect(resolved.encryption.mode == .fullDatabase)
        #expect(resolved.keyOrigin == .existing, "the key is found, not minted")
        #expect(try EstateOpenPosture.existingKey(databaseURL: record.databaseURL, custody: custody) == key, "the key bytes are untouched")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 1, "still exactly one key item")
    }

    @Test("A plaintext manifest with a key beside an absent file resolves to plaintext and leaves the key alone (R-200)")
    func plaintextManifestWithKeyDeclaresPlaintext() throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the plaintext-declaration key check over in-memory custody", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)

        let key = try EstateOpenPosture.provideKey(databaseURL: record.databaseURL, manifest: nil, custody: custody)
        try writeDeclaration(.plaintext, for: record)

        let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(resolved.posture == .newPlaintextDeclared, "a plaintext declaration creates a plaintext estate")
        #expect(resolved.encryption.mode == .plaintext)
        #expect(resolved.keyOrigin == nil, "a declared-plaintext estate takes no key")
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .absent, "the open creates no estate file")
        #expect(try EstateOpenPosture.existingKey(databaseURL: record.databaseURL, custody: custody) == key,
                "the key is untouched by a plaintext declaration")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 1, "still exactly one key item")
    }

    @Test("The own encrypted manifest refusal is independent of earlier ciphertext siblings",
          arguments: [false, true], ["estate.bak.sqlite", "a.sqlite"])
    func encryptedManifestRefusalIgnoresEarlierCiphertext(emptyMain: Bool, siblingName: String) throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the encrypted-manifest refusal with an earlier ciphertext sibling", custody: custody) else { return }
        for entry in ["recordResolve", "pathResolve", "recordProvide"] {
            let directory = try makeTempDirectory()
            defer { cleanup(directory) }
            let record = registeredRecord(in: directory)

            try writeDeclaration(.encrypted, for: record)
            if emptyMain { try Data().write(to: record.databaseURL) }
            let sibling = record.directory.appendingPathComponent(siblingName)
            let siblingBytes = Data(repeating: 0x9a, count: 16)
            try siblingBytes.write(to: sibling)
            let manifestBytes = try Data(contentsOf: record.manifestURL)
            let entries = try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted()
            let initialState: EstateOpenPosture.FileState = emptyMain ? .empty : .absent
            #expect(EstateOpenPosture.fileState(at: record.databaseURL) == initialState)
            #expect(EstateOpenPosture.fileState(at: sibling) == .ciphertext)
            #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "premise: no custody key")

            let text = thrownDescription(for: record) {
                switch entry {
                case "recordResolve":
                    let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
                    return "opened as \(resolved.posture), origin \(String(describing: resolved.keyOrigin))"
                case "pathResolve":
                    let resolved = try EstateOpenPosture.resolveWithKeyOrigin(
                        databaseURL: record.databaseURL, registered: true, manifest: .encrypted, custody: custody)
                    return "opened as \(resolved.posture), origin \(String(describing: resolved.keyOrigin))"
                default:
                    let provided = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
                    return "provided a key, origin \(provided.origin)"
                }
            }
            #expect(text == encryptedManifestWithoutKeyText(for: record), "\(entry): the named refusal and text do not depend on sibling order: \(text)")
            #expect(text.contains("no key was ever made for it"))
            #expect(text.contains("created manifest-first"))
            #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "\(entry): no custody item was minted")
            #expect(!FileManager.default.fileExists(atPath: EstateEncryptionMigrator.installKeyURL(inDirectory: record.directory).path),
                    "no file-based key was created")
            #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted() == entries,
                    "no database, key, backup or other entry was created")
            #expect(EstateOpenPosture.fileState(at: record.databaseURL) == initialState)
            if emptyMain { #expect(try Data(contentsOf: record.databaseURL).isEmpty) }
            #expect(try Data(contentsOf: record.manifestURL) == manifestBytes, "the manifest is unchanged")
            #expect(try Data(contentsOf: sibling) == siblingBytes, "the ciphertext sibling is unchanged")
        }
    }

    @Test("The record key provider does not read a refused manifest for an existing plaintext file")
    func recordProviderDoesNotReadRefusedManifestForPlaintextFile() throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the record provider's lazy manifest read", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)

        try writeDeclaration(.plaintext, for: record)
        let databaseBytes = Data("SQLite format 3\u{0} and a body".utf8)
        try databaseBytes.write(to: record.databaseURL)
        let manifestBytes = Data(#"{"path":"/elsewhere"}"#.utf8)
        try manifestBytes.write(to: record.manifestURL)
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .plaintext)
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "premise: first encryption, no key yet")
        var refusal: EstateOpenPosture.Error?
        do { _ = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody) }
        catch let error as EstateOpenPosture.Error { refusal = error }
        guard case .manifestRefused? = refusal else {
            Issue.record("premise: the catalog refuses the manifest, got \(String(describing: refusal))"); return
        }

        let provided = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
        #expect(provided.origin == .minted, "first encryption of plaintext still provides the first key")
        #expect(provided.key.count == EstateOpenPosture.keyByteCount)
        #expect(try EstateOpenPosture.provideKey(for: record, custody: custody) == provided.key)
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 1)
        #expect(try Data(contentsOf: record.databaseURL) == databaseBytes)
        #expect(try Data(contentsOf: record.manifestURL) == manifestBytes)
    }

    @Test("A catalog-valid oversized encrypted manifest refuses without minting a key",
          arguments: [false, true])
    func oversizedEncryptedManifestRefusesWithoutMinting(emptyMain: Bool) throws {
        let custody = InMemoryEstateKeyCustody()
        guard keychainUsableOrNoted("the oversized encrypted-manifest refusal", custody: custody) else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)

        try writeDeclaration(.encrypted, for: record)
        if emptyMain { try Data().write(to: record.databaseURL) }
        var manifestBytes = try Data(contentsOf: record.manifestURL)
        // JSON whitespace keeps the catalog's manifest valid while exceeding the
        // EstateEncryption scan's bounded-read limit of 65,536 bytes.
        manifestBytes.append(Data(repeating: 0x20, count: 65_537))
        try manifestBytes.write(to: record.manifestURL)
        #expect(try EstateOpenPosture.manifestEncryption(record) == .encrypted, "premise: the catalog gate accepts this encrypted manifest")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "premise: no custody key")
        let entries = try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted()
        let text = thrownDescription(for: record) {
            let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
            return "opened as \(resolved.posture)"
        }
        #expect(text == encryptedManifestWithoutKeyText(for: record), "the catalog declaration decides the refusal, not the scan's size limit")
        #expect(estateKeyItemCount(for: record.databaseURL, custody: custody) == 0, "no custody item was minted")
        #expect(!FileManager.default.fileExists(atPath: EstateEncryptionMigrator.installKeyURL(inDirectory: record.directory).path),
                "no file-based key was created")
        #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted() == entries,
                "no database, key, backup or other entry was created")
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == (emptyMain ? .empty : .absent))
        if emptyMain { #expect(try Data(contentsOf: record.databaseURL).isEmpty) }
        #expect(try Data(contentsOf: record.manifestURL) == manifestBytes, "the refused manifest is unchanged")
    }
}
