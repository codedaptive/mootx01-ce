// EncryptionModeTests.swift
//
// At-rest encryption modes 1–3.
// Verifies the shape of EstateEncryptionConfig per encryption mode:
// plaintext mints no key; the two encrypting modes mint a key and a
// stable identifier.

import Testing
import PersistenceKit

struct EncryptionModeTests {

    @Test(arguments: [EstateEncryptionConfig(.off), EstateEncryptionConfig.off])
    func offConfigCarriesNoKey(config: EstateEncryptionConfig) throws {
        #expect(config.mode == .off)
        #expect(config.keyIdentifier == nil)
        #expect(config.key == nil)
        #expect(try config.fullDatabaseKeyHex == nil)
        #expect(!config.usesRowCrypto)
    }

    /// Mode 1: plaintext stores neither a key nor an identifier.
    @Test func plaintextStoresNoKey() {
        let config = EstateEncryptionConfig(.plaintext)
        #expect(config.mode == .plaintext)
        #expect(config.keyIdentifier == nil)
        // `key` is package-scoped; the test target is in-package so it can
        // assert the key was not minted.
        #expect(config.key == nil)
    }

    /// Mode 2: row encryption mints a fresh key and a stable identifier.
    @Test func rowEncryptionGeneratesKeyAndIdentifier() {
        let config = EstateEncryptionConfig(.rowEncryption)
        #expect(config.mode == .rowEncryption)
        #expect(config.keyIdentifier != nil)
        #expect(!(config.keyIdentifier?.isEmpty ?? true))
        #expect(config.key != nil)
    }

    /// Mode 3: full-database encryption mints a fresh key and identifier.
    @Test func fullDatabaseGeneratesKeyAndIdentifier() {
        let config = EstateEncryptionConfig(.fullDatabase)
        #expect(config.mode == .fullDatabase)
        #expect(config.keyIdentifier != nil)
        #expect(!(config.keyIdentifier?.isEmpty ?? true))
        #expect(config.key != nil)
    }
}
