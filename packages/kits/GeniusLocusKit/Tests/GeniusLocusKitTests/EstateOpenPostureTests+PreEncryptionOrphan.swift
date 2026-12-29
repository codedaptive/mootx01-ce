// EstateOpenPostureTests+PreEncryptionOrphan.swift
// EstateOpenPostureTests: the orphaned pre-encryption aside refusal (R-93) (suite declared in EstateOpenPostureTests.swift).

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

    // MARK: - The orphaned pre-encryption aside (R-93)
    //
    // A swap that moved the plaintext estate to `<estate>.pre-encryption` and did
    // not bring it back leaves an aside with no estate file beside it, or only a
    // zero-length one. Creating a new estate there would strand the aside, so every
    // open path refuses before any key is loaded or minted (EstateEncryption Caller
    // duty 12). The refusal carries the MigrationError's own text, and the directory
    // is left as found.

    /// The refusal text the R-93 guard produces for the aside at `aside`: the
    /// MigrationError's description over the aside's path as `URL.path` spells it.
    /// The guard builds `recovery` from the database URL's `url.path` and does not
    /// standardize it, so this helper does not standardize either.
    private func preEncryptionOrphanText(aside: URL) -> String {
        EstateEncryptionMigrator.MigrationError.preEncryptionOrphan(recovery: aside.path).description
    }

    @Test("A registered estate missing beside its pre-encryption aside is refused with the R-93 text, and nothing is created or minted")
    func orphanedRegisteredEstateIsRefusedAndMintsNothing() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        let aside = directory.appendingPathComponent("estate.sqlite.pre-encryption")
        try plaintextAsideBytes().write(to: aside)
        #expect(EstateOpenPosture.fileState(at: databaseURL) == .absent, "premise: the canonical file is absent")
        if EstateOpenPosture.isKeyCustodyAvailable {
            #expect(throws: (any Error).self, "premise: no key yet") {
                _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
            }
        }

        var thrown: (any Error)?
        do {
            _ = try EstateOpenPosture.resolveWithKeyOrigin(
                databaseURL: databaseURL, registered: true, manifest: nil, custody: custody)
        } catch { thrown = error }
        guard case EstateOpenPosture.Error.preEncryptionOrphan(let refusedURL, let recovery)? = thrown else {
            Issue.record("the refusal maps to .preEncryptionOrphan, got \(String(describing: thrown))")
            return
        }
        #expect(refusedURL == databaseURL, "the refusal names the database URL it refused")
        #expect(recovery == aside.path, "the refusal's recovery is the aside's path, as the guard spells it")
        #expect(thrown.map { String(describing: $0) } == preEncryptionOrphanText(aside: aside),
                "the refusal carries the MigrationError text over the aside's path")

        #expect(!FileManager.default.fileExists(atPath: databaseURL.path),
                "the refusal creates nothing at the canonical path")
        #expect(try Data(contentsOf: aside) == plaintextAsideBytes(), "the aside is byte-identical")
        if EstateOpenPosture.isKeyCustodyAvailable {
            #expect(throws: (any Error).self, "no custody key was minted for the refused path") {
                _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
            }
        }
    }

    @Test("The R-93 refusal holds on the old resolve form, for a transient estate, and whatever the declaration")
    func orphanRefusalHoldsAcrossFormsAndKinds() throws {
        let custody = InMemoryEstateKeyCustody()
        for oldForm in [true, false] {
            for (registered, declaresPlaintext) in [(true, false), (true, true), (false, false), (false, true)] {
                let label = "oldForm \(oldForm), registered \(registered), declaresPlaintext \(declaresPlaintext)"
                let directory = try makeTempDirectory()
                defer { cleanup(directory) }
                let databaseURL = directory.appendingPathComponent("estate.sqlite")

                let aside = directory.appendingPathComponent("estate.sqlite.pre-encryption")
                try plaintextAsideBytes().write(to: aside)
                #expect(EstateOpenPosture.fileState(at: databaseURL) == .absent, "premise: the canonical file is absent (\(label))")

                var thrown: (any Error)?
                do {
                    if oldForm {
                        _ = try EstateOpenPosture.resolve(
                            databaseURL: databaseURL, registered: registered, manifest: declaresPlaintext ? .plaintext : nil, custody: custody)
                    } else {
                        _ = try EstateOpenPosture.resolveWithKeyOrigin(
                            databaseURL: databaseURL, registered: registered, manifest: declaresPlaintext ? .plaintext : nil, custody: custody)
                    }
                } catch { thrown = error }
                guard case EstateOpenPosture.Error.preEncryptionOrphan(let refusedURL, let recovery)? = thrown else {
                    Issue.record("expected preEncryptionOrphan (\(label)), got \(String(describing: thrown))"); continue
                }
                #expect(refusedURL == databaseURL, "the refusal names the database URL it refused (\(label))")
                #expect(recovery == aside.path, "the recovery is the aside's path, as the guard spells it (\(label))")
                #expect(thrown.map { String(describing: $0) } == preEncryptionOrphanText(aside: aside),
                        "the R-93 text (\(label))")
                #expect(!FileManager.default.fileExists(atPath: databaseURL.path),
                        "nothing created at the canonical path (\(label))")
                #expect(try Data(contentsOf: aside) == plaintextAsideBytes(), "the aside is byte-identical (\(label))")
                if EstateOpenPosture.isKeyCustodyAvailable {
                    #expect(throws: (any Error).self, "no custody key minted (\(label))") {
                        _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
                    }
                }
            }
        }
    }

    @Test("provideKeyWithOrigin and provideKey refuse an orphaned path with the R-93 text, and mint no key")
    func provideKeyRefusesAnOrphanedPathAndMintsNothing() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        let aside = directory.appendingPathComponent("estate.sqlite.pre-encryption")
        try plaintextAsideBytes().write(to: aside)
        let expected = preEncryptionOrphanText(aside: aside)
        #expect(throws: (any Error).self, "premise: no key yet") {
            _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
        }

        var withOrigin: (any Error)?
        do { _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: databaseURL, manifest: nil, custody: custody) } catch { withOrigin = error }
        guard case EstateOpenPosture.Error.preEncryptionOrphan(let refusedURL, let recovery)? = withOrigin else {
            Issue.record("provideKeyWithOrigin maps to .preEncryptionOrphan, got \(String(describing: withOrigin))")
            return
        }
        #expect(refusedURL == databaseURL, "provideKeyWithOrigin names the database URL it refused")
        #expect(recovery == aside.path, "provideKeyWithOrigin's recovery is the aside's path, as the guard spells it")
        #expect(withOrigin.map { String(describing: $0) } == expected, "provideKeyWithOrigin carries the R-93 text")

        var plain: (any Error)?
        do { _ = try EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil, custody: custody) } catch { plain = error }
        #expect(plain is EstateOpenPosture.Error, "provideKey refuses as an EstateOpenPosture.Error")
        #expect(plain.map { String(describing: $0) } == expected, "provideKey carries the R-93 text")

        #expect(throws: (any Error).self, "neither call minted a key for the orphaned path") {
            _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
        }
        #expect(!FileManager.default.fileExists(atPath: databaseURL.path), "nothing created at the canonical path")
        #expect(try Data(contentsOf: aside) == plaintextAsideBytes(), "the aside is byte-identical")
    }

    @Test("A zero-length canonical file beside its pre-encryption aside is refused with the R-93 text, and nothing is minted")
    func emptyOrphanedRegisteredEstateIsRefusedAndMintsNothing() throws {
        let custody = InMemoryEstateKeyCustody()
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        let aside = directory.appendingPathComponent("estate.sqlite.pre-encryption")
        try Data().write(to: databaseURL)
        try plaintextAsideBytes().write(to: aside)
        #expect(EstateOpenPosture.fileState(at: databaseURL) == .empty,
                "premise: the canonical file is zero-length and not linked")
        if EstateOpenPosture.isKeyCustodyAvailable {
            #expect(throws: (any Error).self, "premise: no key yet") {
                _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
            }
        }

        var thrown: (any Error)?
        do {
            _ = try EstateOpenPosture.resolveWithKeyOrigin(
                databaseURL: databaseURL, registered: true, manifest: nil, custody: custody)
        } catch { thrown = error }
        guard case EstateOpenPosture.Error.preEncryptionOrphan(let refusedURL, let recovery)? = thrown else {
            Issue.record("the refusal maps to .preEncryptionOrphan, got \(String(describing: thrown))")
            return
        }
        #expect(refusedURL == databaseURL, "the refusal names the database URL it refused")
        #expect(recovery == aside.path, "the refusal's recovery is the aside's path, as the guard spells it")
        #expect(thrown.map { String(describing: $0) } == preEncryptionOrphanText(aside: aside),
                "the refusal carries the MigrationError text over the aside's path")

        #expect(FileManager.default.fileExists(atPath: databaseURL.path),
                "the zero-length canonical file is left in place")
        #expect(try Data(contentsOf: databaseURL).isEmpty, "the canonical file is still zero-length")
        #expect(try Data(contentsOf: aside) == plaintextAsideBytes(), "the aside is byte-identical")
        if EstateOpenPosture.isKeyCustodyAvailable {
            #expect(throws: (any Error).self, "no custody key was minted for the refused path") {
                _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
            }
        }
    }

    @Test("The R-93 refusal over a zero-length canonical file holds on the old resolve form, for a transient estate, and whatever the declaration")
    func emptyOrphanRefusalHoldsAcrossFormsAndKinds() throws {
        let custody = InMemoryEstateKeyCustody()
        for oldForm in [true, false] {
            for (registered, declaresPlaintext) in [(true, false), (true, true), (false, false), (false, true)] {
                let label = "oldForm \(oldForm), registered \(registered), declaresPlaintext \(declaresPlaintext)"
                let directory = try makeTempDirectory()
                defer { cleanup(directory) }
                let databaseURL = directory.appendingPathComponent("estate.sqlite")

                let aside = directory.appendingPathComponent("estate.sqlite.pre-encryption")
                try Data().write(to: databaseURL)
                try plaintextAsideBytes().write(to: aside)
                #expect(EstateOpenPosture.fileState(at: databaseURL) == .empty,
                        "premise: the canonical file is zero-length (\(label))")

                var thrown: (any Error)?
                do {
                    if oldForm {
                        _ = try EstateOpenPosture.resolve(
                            databaseURL: databaseURL, registered: registered, manifest: declaresPlaintext ? .plaintext : nil, custody: custody)
                    } else {
                        _ = try EstateOpenPosture.resolveWithKeyOrigin(
                            databaseURL: databaseURL, registered: registered, manifest: declaresPlaintext ? .plaintext : nil, custody: custody)
                    }
                } catch { thrown = error }
                guard case EstateOpenPosture.Error.preEncryptionOrphan(let refusedURL, let recovery)? = thrown else {
                    Issue.record("expected preEncryptionOrphan (\(label)), got \(String(describing: thrown))"); continue
                }
                #expect(refusedURL == databaseURL, "the refusal names the database URL it refused (\(label))")
                #expect(recovery == aside.path, "the recovery is the aside's path, as the guard spells it (\(label))")
                #expect(thrown.map { String(describing: $0) } == preEncryptionOrphanText(aside: aside),
                        "the R-93 text (\(label))")
                #expect(try Data(contentsOf: databaseURL).isEmpty,
                        "the zero-length canonical file is left as it was (\(label))")
                #expect(try Data(contentsOf: aside) == plaintextAsideBytes(), "the aside is byte-identical (\(label))")
                if EstateOpenPosture.isKeyCustodyAvailable {
                    #expect(throws: (any Error).self, "no custody key minted (\(label))") {
                        _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
                    }
                }
            }
        }
    }

    @Test("provideKeyWithOrigin and provideKey refuse a zero-length canonical file beside its aside with the R-93 text, and mint no key")
    func provideKeyRefusesAnEmptyOrphanedPathAndMintsNothing() throws {
        let custody = InMemoryEstateKeyCustody()
        guard EstateOpenPosture.isKeyCustodyAvailable else { return }
        let directory = try makeTempDirectory()
        defer { cleanup(directory) }
        let databaseURL = directory.appendingPathComponent("estate.sqlite")

        let aside = directory.appendingPathComponent("estate.sqlite.pre-encryption")
        try Data().write(to: databaseURL)
        try plaintextAsideBytes().write(to: aside)
        let expected = preEncryptionOrphanText(aside: aside)
        #expect(throws: (any Error).self, "premise: no key yet") {
            _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
        }

        var withOrigin: (any Error)?
        do { _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: databaseURL, manifest: nil, custody: custody) } catch { withOrigin = error }
        guard case EstateOpenPosture.Error.preEncryptionOrphan(let refusedURL, let recovery)? = withOrigin else {
            Issue.record("provideKeyWithOrigin maps to .preEncryptionOrphan, got \(String(describing: withOrigin))")
            return
        }
        #expect(refusedURL == databaseURL, "provideKeyWithOrigin names the database URL it refused")
        #expect(recovery == aside.path, "provideKeyWithOrigin's recovery is the aside's path, as the guard spells it")
        #expect(withOrigin.map { String(describing: $0) } == expected, "provideKeyWithOrigin carries the R-93 text")

        var plain: (any Error)?
        do { _ = try EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil, custody: custody) } catch { plain = error }
        #expect(plain is EstateOpenPosture.Error, "provideKey refuses as an EstateOpenPosture.Error")
        #expect(plain.map { String(describing: $0) } == expected, "provideKey carries the R-93 text")

        #expect(throws: (any Error).self, "neither call minted a key for the zero-length orphaned path") {
            _ = try EstateOpenPosture.existingKey(databaseURL: databaseURL, custody: custody)
        }
        #expect(try Data(contentsOf: databaseURL).isEmpty, "the zero-length canonical file is left as it was")
        #expect(try Data(contentsOf: aside) == plaintextAsideBytes(), "the aside is byte-identical")
    }
}
