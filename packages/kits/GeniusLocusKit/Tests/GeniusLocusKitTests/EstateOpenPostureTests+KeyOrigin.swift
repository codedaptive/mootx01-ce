// EstateOpenPostureTests+KeyOrigin.swift
// EstateOpenPostureTests: key origin cases (R-81 step 1) (suite declared in EstateOpenPostureTests.swift).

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

    // MARK: - Key origin (R-81 step 1)
    //
    // The origin says how the key was reached: minted by this call, found
    // already held, or recovered from a backup. Swift custody has no backup
    // record (R-12), so no Swift path reports a backup recovery. Each
    // origin-bearing form returns the same posture or key as its old twin;
    // the old forms are removed in R-81 step 3.

    /// The four origins by name. The exhaustive switch makes a missing or extra
    /// `KeyOrigin` case a compile error here, not a silent mismatch elsewhere.
    private func originName(_ origin: EstateOpenPosture.KeyOrigin) -> String {
        switch origin {
        case .minted: return "minted"
        case .existing: return "existing"
        case .recreatedFromBackup: return "recreatedFromBackup"
        case .restoredFromBackup: return "restoredFromBackup"
        }
    }

    /// S1: the plaintext paths never take a key, so they carry no origin. Needs
    /// no Keychain, so it runs on every host.
    @Test("S1 — a declared-plaintext new estate and a plaintext file carry no key origin")
    func plaintextPathsCarryNoKeyOrigin() async throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let declared = try EstateOpenPosture.resolveWithKeyOrigin(
            databaseURL: directory.appendingPathComponent("estate.sqlite"),
            registered: true, manifest: .plaintext, custody: custody)
        #expect(declared.encryption.mode == .plaintext)
        #expect(declared.posture == .newPlaintextDeclared)
        #expect(declared.keyOrigin == nil, "a declared-plaintext estate is never keyed, so it has no origin")

        // The plaintext file is the fixture's estate, as the other plaintext tests open it.
        let manifest = try await TwentyRowEstateFixture.generate(
            at: TestScratch.directory.appendingPathComponent("estate.sqlite"))
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let existing = try EstateOpenPosture.resolveWithKeyOrigin(
            databaseURL: manifest.estateURL, registered: true, manifest: nil, custody: custody)
        #expect(existing.encryption.mode == .plaintext)
        #expect(existing.posture == .existingPlaintext)
        #expect(existing.keyOrigin == nil, "a plaintext file is never keyed, so it has no origin")
    }

    /// S2: a new registered estate with no key mints on the first call, and the
    /// second call finds the same bytes. Covers both `provideKeyWithOrigin`
    /// overloads, since each is a separate member.
    @Test("S2 — a new registered estate mints its key once; the next call finds the same bytes")
    func newEstateKeyMintsOnceThenFinds() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        let minted: (key: Data, origin: EstateOpenPosture.KeyOrigin)
        minted = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: databaseURL, manifest: nil, custody: custody)
        #expect(minted.origin == .minted, "the first call creates the estate's first key")
        #expect(minted.key.count == EstateOpenPosture.keyByteCount)
        let found = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: databaseURL, manifest: nil, custody: custody)
        #expect(found.origin == .existing, "the second call finds the key the first made")
        #expect(found.key == minted.key, "the same key bytes come back")
        #expect(found.origin != .recreatedFromBackup && found.origin != .restoredFromBackup)

        // The record overload, over a second registered estate, follows the same rule.
        let record = registeredRecord(in: directory, name: "record-form")

        let recordMinted = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
        #expect(recordMinted.origin == .minted)
        let recordFound = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
        #expect(recordFound.origin == .existing)
        #expect(recordFound.key == recordMinted.key)
    }

    @Test("S3 — resolveWithKeyOrigin reports minted for a new estate and existing for the ciphertext it then writes")
    func resolveWithKeyOriginTracksNewThenExisting() async throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)

        let first = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(first.posture == .newEncrypted)
        #expect(first.keyOrigin == .minted, "the first run mints the estate's key")

        _ = try await drawerCount(of: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0),
            encryptionConfig: first.encryption), now: fixedReferenceTime)
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == .ciphertext, "premise: the estate is ciphertext on disk")

        let second = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(second.posture == .existingEncrypted)
        #expect(second.keyOrigin == .existing, "the key is found, not minted, on the reopen")
        let viaURL = try EstateOpenPosture.resolveWithKeyOrigin(
            databaseURL: record.databaseURL, registered: true, manifest: nil, custody: custody)
        #expect(viaURL.posture == .existingEncrypted)
        #expect(viaURL.keyOrigin == .existing, "the URL overload reports the same origin")
    }

    /// S4 (shape): the enum has exactly the four cases and compares by value.
    /// The count is pinned by `originName`'s exhaustive switch.
    @Test("S4 — KeyOrigin has exactly four equatable cases")
    func keyOriginHasFourEquatableCases() {
        let every: [EstateOpenPosture.KeyOrigin] = [.minted, .existing, .recreatedFromBackup, .restoredFromBackup]
        #expect(every.map { originName($0) } == ["minted", "existing", "recreatedFromBackup", "restoredFromBackup"])
        #expect(Set(every.map { originName($0) }).count == 4, "the four cases are distinct")
        #expect(EstateOpenPosture.KeyOrigin.minted == .minted)
        #expect(EstateOpenPosture.KeyOrigin.minted != .existing)
    }

    /// S4 (behaviour): across the first-run and reopen flows, Swift custody
    /// returns only `.minted` or `.existing`, never a backup recovery.
    @Test("S4 — Swift custody never reports a backup recovery across the first-run and reopen flows")
    func swiftCustodyNeverReportsABackupRecovery() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)

        let minted: (key: Data, origin: EstateOpenPosture.KeyOrigin)
        minted = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
        let found = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody)
        let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        let origins: [EstateOpenPosture.KeyOrigin?] = [minted.origin, found.origin, resolved.keyOrigin]
        #expect(!origins.contains(.recreatedFromBackup), "Swift has no backup record, so it cannot recreate from one: \(origins)")
        #expect(!origins.contains(.restoredFromBackup), "Swift has no backup record, so it cannot restore from one: \(origins)")
        #expect(resolved.keyOrigin != nil, "an encrypted posture always carries an origin")
    }

    /// S5: the old forms return the same key and posture as the origin forms.
    /// This half needs no Keychain: the plaintext resolves agree on every host.
    @Test("S5 — the old resolve forms return the same posture and encryption as the origin forms for plaintext estates")
    func oldResolveFormsAgreeOnPlaintext() async throws {
        let custody = InMemoryEstateKeyCustody()
        let manifest = try await TwentyRowEstateFixture.generate(
            at: TestScratch.directory.appendingPathComponent("estate.sqlite"))
        defer { TwentyRowEstateFixture.cleanup(manifest) }
        let oldURL = try EstateOpenPosture.resolve(
            databaseURL: manifest.estateURL, registered: true, manifest: nil, custody: custody)
        let newURL = try EstateOpenPosture.resolveWithKeyOrigin(
            databaseURL: manifest.estateURL, registered: true, manifest: nil, custody: custody)
        #expect(oldURL.posture == newURL.posture)
        #expect(oldURL.posture == .existingPlaintext)
        #expect(oldURL.encryption.mode == newURL.encryption.mode)

        // The record overloads, with a manifest that declares plaintext.
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let record = registeredRecord(in: directory)
        try EstateCatalog.writeManifest(EstateManifest(
            name: record.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: .plaintext, created: "2026-09-08T00:00:00Z"), to: record)
        let oldRecord = try EstateOpenPosture.resolve(for: record, custody: custody)
        let newRecord = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(oldRecord.posture == newRecord.posture)
        #expect(oldRecord.posture == .newPlaintextDeclared)
        #expect(oldRecord.encryption.mode == newRecord.encryption.mode)
    }

    /// S5 (key half): the old `provideKey` forms return the same bytes as the
    /// origin forms, in either order.
    @Test("S5 — the old provideKey forms return the same key bytes as the origin forms")
    func oldProvideKeyFormsAgreeWithOriginForms() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let oldFirst = directory.appendingPathComponent("old-first.sqlite")
        let newFirst = directory.appendingPathComponent("new-first.sqlite")


        // The old form mints; the origin form then finds the same bytes.
        let oldKey: Data
        oldKey = try EstateOpenPosture.provideKey(databaseURL: oldFirst, manifest: nil, custody: custody)
        let foundByNew = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: oldFirst, manifest: nil, custody: custody)
        #expect(foundByNew.key == oldKey, "the origin form returns the key the old form minted")
        #expect(foundByNew.origin == .existing)

        // The origin form mints; the old form then finds the same bytes.
        let mintedByNew = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: newFirst, manifest: nil, custody: custody)
        #expect(mintedByNew.origin == .minted)
        #expect(try EstateOpenPosture.provideKey(databaseURL: newFirst, manifest: nil, custody: custody) == mintedByNew.key,
                "the old form returns the key the origin form minted")
    }
}
