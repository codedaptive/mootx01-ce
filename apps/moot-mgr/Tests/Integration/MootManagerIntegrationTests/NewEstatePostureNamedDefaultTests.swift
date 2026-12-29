// NewEstatePostureNamedDefaultTests.swift
//
// The record named default decides, not the active one (S-222).

#if canImport(Security)
import Testing
import Foundation
import Synchronization
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

// MARK: - The record named default (S-222)

/// R-298's "default estate" is the catalog record NAMED `default`
/// (`EstateCatalog.defaultName`), not the active record at index zero (S-222). Each
/// gate puts a different estate at index zero and checks the posture through both
/// `NewEstatePostureSource.defaultEstate.resolve()` and an SQLite
/// `EstateAdmin.makeStorage`. With no record named `default`
/// the posture is encrypted, whatever the active estate declares.
@Suite("NewEstatePosture: the record named default decides, not the active one (S-222)")
struct NewEstatePostureNamedDefaultTests {

    /// S-222 case 1. `default` declares encrypted; `other`, active, declares plaintext.
    /// The new admin estate is encrypted, per `default`.
    @Test("S-222: an encrypted `default` makes ciphertext while a plaintext estate is active")
    func encryptedDefaultWinsOverPlaintextActive() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                let catalog = try writeCatalogWithOtherActive(
                    defaultEncryption: .encrypted, activeEncryption: .plaintext)
                #expect(catalog.active.name == otherEstateName,
                        "fixture: `other` must be active (index zero)")
                #expect(NewEstatePostureSource.defaultEstate.resolve() == .encrypted,
                        "the record named default declares encrypted; the active record must not decide")
                let admin = makeAdmin(fx, posture: .defaultEstate)
                _ = try await admin.makeStorage(backend: .sqlite)
                // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.
                try expectOneCiphertextEstate(fx)
            }
        }
    }

    /// S-222 case 2. `default` declares plaintext; `other`, active, declares encrypted.
    /// The new admin estate is plaintext, per `default`, and no key is created.
    @Test("S-222: a plaintext `default` makes plaintext while an encrypted estate is active")
    func plaintextDefaultWinsOverEncryptedActive() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                let catalog = try writeCatalogWithOtherActive(
                    defaultEncryption: .plaintext, activeEncryption: .encrypted)
                #expect(catalog.active.name == otherEstateName,
                        "fixture: `other` must be active (index zero)")
                #expect(NewEstatePostureSource.defaultEstate.resolve() == .plaintext,
                        "the record named default declares plaintext; the active record must not decide")
                let admin = makeAdmin(fx, posture: .defaultEstate)
                _ = try await admin.makeStorage(backend: .sqlite)
                // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.
                let names = estateFileNames(in: fx.estates)
                #expect(names.count == 1, "one new estate file expected, found \(names)")
                let file = fx.estates.appendingPathComponent(try #require(names.first))
                #expect(try headerForm(of: file) == .plaintext,
                        "a plaintext `default` must write the SQLite header")
                #expect(try fx.store.loadExistingKey() == nil,
                        "a plaintext estate must not create a key")
            }
        }
    }

    @Test("S-222: an off default wins over an encrypted active estate")
    func offDefaultWinsOverEncryptedActive() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                let catalog = try writeCatalogWithOtherActive(
                    defaultEncryption: .off, activeEncryption: .encrypted)
                #expect(catalog.active.name == otherEstateName)
                #expect(NewEstatePostureSource.defaultEstate.resolve() == .off)
            }
        }
    }

    /// S-222 case 3. The catalog has no record named `default`: it is removed through
    /// the kit's `remove(name:)` after `other` is activated. `other`, active, declares
    /// plaintext. The new admin estate is encrypted.
    @Test("S-222: with no record named `default`, a plaintext active estate still makes ciphertext")
    func noDefaultRecordResolvesEncrypted() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                var catalog = try writeCatalogWithOtherActive(
                    defaultEncryption: .plaintext, activeEncryption: .plaintext)
                try catalog.remove(name: EstateCatalog.defaultName)
                let saved = try EstateCatalog.load()
                #expect(saved.record(named: EstateCatalog.defaultName) == nil,
                        "fixture: the saved catalog must hold no record named default")
                #expect(saved.active.name == otherEstateName,
                        "fixture: `other` must be active (index zero)")
                #expect(NewEstatePostureSource.defaultEstate.resolve() == .encrypted,
                        "no record named default must resolve to encrypted")
                let admin = makeAdmin(fx, posture: .defaultEstate)
                _ = try await admin.makeStorage(backend: .sqlite)
                // Provision success is covered by gateAEncryptedPostureWritesCiphertext and gateBPlaintextPostureWritesPlaintextWithoutKey.
                try expectOneCiphertextEstate(fx)
            }
        }
    }
}
#endif
