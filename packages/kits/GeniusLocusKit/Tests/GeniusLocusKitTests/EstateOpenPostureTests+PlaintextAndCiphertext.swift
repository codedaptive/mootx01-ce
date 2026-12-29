// EstateOpenPostureTests+PlaintextAndCiphertext.swift
// EstateOpenPostureTests: existing plaintext estates keep opening; ciphertext without a key fails closed (suite declared in EstateOpenPostureTests.swift).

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

    // MARK: - Existing plaintext estate keeps opening

    @Test("An existing plaintext fixture estate resolves to the plaintext posture")
    func existingPlaintextEstateStaysPlaintext() async throws {
        let custody = InMemoryEstateKeyCustody()
        // In the test case's scratch directory: the fixture's own cleanup
        // removes the estate files but not the folder it generated them in.
        let manifest = try await TwentyRowEstateFixture.generate(
            at: TestScratch.directory.appendingPathComponent("estate.sqlite"))
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let resolved = try EstateOpenPosture.resolve(
            databaseURL: manifest.estateURL, registered: true, manifest: nil, custody: custody)
        #expect(resolved.posture == .existingPlaintext,
            "an existing plaintext estate must keep opening as plaintext — migration is `mootx01 upgrade` only")
        #expect(resolved.encryption.mode == .plaintext)
    }

    @Test("A plaintext fixture estate still reads all twenty drawers with no key")
    func plaintextEstateRemainsReadableWithoutAKey() async throws {
        let custody = InMemoryEstateKeyCustody()
        // The scratch directory, for the reason given in the first test above.
        let manifest = try await TwentyRowEstateFixture.generate(
            at: TestScratch.directory.appendingPathComponent("estate.sqlite"))
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let resolved = try EstateOpenPosture.resolve(
            databaseURL: manifest.estateURL, registered: true, manifest: nil, custody: custody)
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: manifest.estateURL, busyTimeout: 5.0),
            encryptionConfig: resolved.encryption)
        #expect(try await drawerCount(of: configuration, now: fixedReferenceTime) == manifest.drawerCount)
    }

    // MARK: - Ciphertext estate with no key fails closed

    @Test("A ciphertext estate whose key is unavailable fails closed and is left untouched")
    func ciphertextEstateWithoutKeyFailsClosed() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let encrypted = directory.appendingPathComponent("orphaned-ciphertext.sqlite")
        let bytes = ciphertextBytes(seed: 53)
        try bytes.write(to: encrypted)
        #expect(EstateOpenPosture.fileState(at: encrypted) == .ciphertext, "test premise")

        #expect(throws: EstateOpenPosture.Error.self) {
            _ = try EstateOpenPosture.resolve(databaseURL: encrypted, registered: true, manifest: nil, custody: custody)
        }
        #expect(try Data(contentsOf: encrypted) == bytes,
            "a failed open must leave the encrypted file byte-for-byte untouched")
    }

    @Test("existingKey never mints a key for an estate that has none")
    func existingKeyDoesNotMint() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        #expect(throws: (any Error).self) {
            _ = try EstateOpenPosture.existingKey(databaseURL: directory.appendingPathComponent("never-keyed.sqlite"), custody: custody)
        }
    }

    @Test("A registered ciphertext estate with no key hard-stops with the Keychain fix-it and mints nothing")
    func ciphertextEstateWithoutKeyHardStopsWithTheFixIt() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let encrypted = directory.appendingPathComponent("estate.sqlite")

        try ciphertextBytes(seed: 61).write(to: encrypted)
        var thrown: EstateOpenPosture.Error?
        do {
            _ = try EstateOpenPosture.resolve(databaseURL: encrypted, registered: true, manifest: nil, custody: custody)
        } catch let error as EstateOpenPosture.Error { thrown = error }
        guard case .encryptedEstateKeyMissing(_, let underlying)? = thrown else {
            Issue.record("expected encryptedEstateKeyMissing, got \(String(describing: thrown))"); return
        }
        // KeychainKeyStore.loadKey's fix-it (K-7, K-8), as given.
        #expect(underlying.contains("MOOTx01 will not make a new key"), "the load's fix-it text: \(underlying)")
        #expect(throws: (any Error).self, "no key was minted for the encrypted estate") {
            _ = try EstateOpenPosture.existingKey(databaseURL: encrypted, custody: custody)
        }
    }

    @Test("provideKey never mints a key for an existing encrypted estate")
    func provideKeyNeverMintsOverAnEncryptedEstate() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let encrypted = directory.appendingPathComponent("estate.sqlite")

        try ciphertextBytes(seed: 67).write(to: encrypted)
        var thrown: EstateOpenPosture.Error?
        do { _ = try EstateOpenPosture.provideKey(databaseURL: encrypted, manifest: nil, custody: custody) }
        catch let error as EstateOpenPosture.Error { thrown = error }
        guard case .encryptedEstateKeyMissing? = thrown else {
            Issue.record("expected encryptedEstateKeyMissing, got \(String(describing: thrown))"); return
        }
        #expect(throws: (any Error).self, "no key was minted for the encrypted estate") {
            _ = try EstateOpenPosture.existingKey(databaseURL: encrypted, custody: custody)
        }
    }

    /// R-55, EstateEncryption Caller duty 9: a zero-length estate file that
    /// another name also links to classifies `.ciphertext`, and the open
    /// refuses it with the "has other links" text naming the path, before any
    /// key call. A registered estate with a custody key does not get that key
    /// handed to SQLCipher, and a transient one gets the same refusal. The
    /// file stays zero-length.
    @Test("An empty estate file with a second hard link is refused with the other-links text, key or no key")
    func emptyEstateFileWithASecondHardLinkIsRefused() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        // The key is made BEFORE the file exists: `provideKey` creates a first
        // key only while no ciphertext file is there.
        let keyed = EstateOpenPosture.isKeyCustodyAvailable
            && (try? EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil, custody: custody)) != nil
        try Data().write(to: databaseURL)
        try FileManager.default.linkItem(at: databaseURL, to: directory.appendingPathComponent("another-name.sqlite"))
        #expect(EstateOpenPosture.fileState(at: databaseURL) == .ciphertext, "premise: R-55 classifies it ciphertext")
        var cases: [(registered: Bool, declaresPlaintext: Bool)] = [(false, false), (true, true)]
        if keyed { cases.append((true, false)) }
        for (registered, declaresPlaintext) in cases {
            var thrown: EstateOpenPosture.Error?
            do {
                let opened = try EstateOpenPosture.resolve(databaseURL: databaseURL, registered: registered,
                                                           manifest: declaresPlaintext ? .plaintext : nil, custody: custody)
                Issue.record("an estate file with other links was opened as \(opened.posture)")
            } catch let error as EstateOpenPosture.Error { thrown = error }
            guard case .estateFileHasOtherLinks(let refused)? = thrown else {
                Issue.record("expected estateFileHasOtherLinks, got \(String(describing: thrown))"); continue
            }
            #expect(refused == databaseURL)
            let text = thrown?.description ?? ""
            #expect(text.contains(databaseURL.path), "the refusal names the path: \(text)")
            #expect(text.contains("has other links"), "the R-55 text (registered \(registered)): \(text)")
        }
        #expect(try Data(contentsOf: databaseURL).isEmpty, "the estate file is untouched")
        if !keyed {
            withKnownIssue("Key custody unavailable on this runner; the keyed registered case was not exercised") {
                Issue.record("keyed case skipped")
            }
        }
    }

    @Test("A key for a plaintext file reports encryption pending; the file still opens plaintext")
    func keyForAPlaintextFileReportsEncryptionPending() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        try Data("SQLite format 3\u{0} and a body".utf8).write(to: databaseURL)
        #expect(try EstateOpenPosture.encryptionPending(databaseURL: databaseURL, registered: true, custody: custody) == false)
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        // The first-encryption path's key: the file is plaintext, so it may be created.
        _ = try EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil, custody: custody)
        #expect(try EstateOpenPosture.encryptionPending(databaseURL: databaseURL, registered: true, custody: custody))
        #expect(try EstateOpenPosture.encryptionPending(databaseURL: databaseURL, registered: false, custody: custody) == false,
                "a transient estate has no custody, so nothing is pending for it")
        let resolved = try EstateOpenPosture.resolve(databaseURL: databaseURL, registered: true, manifest: nil, custody: custody)
        #expect(resolved.posture == .existingPlaintext, "the file's header decides, not the key (R-32)")
        #expect(resolved.encryption.mode == .plaintext)
        #expect(EstateOpenPosture.encryptionPendingNotice == "encryption pending: run mootx01 upgrade")
    }
}
