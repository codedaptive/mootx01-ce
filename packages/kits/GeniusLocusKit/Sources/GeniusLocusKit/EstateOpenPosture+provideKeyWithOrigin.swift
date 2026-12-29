// EstateOpenPosture+provideKeyWithOrigin.swift
//
// The key for an estate, with its origin. The rule is in EstateOpenPosture.swift.

import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

#if canImport(Security)
import Security
#endif
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

extension EstateOpenPosture {

    /// The key for a catalog record, with its origin.
    ///
    /// A transient record declaring encryption throws `Error.encryptedEstateKeyMissing` before
    /// custody is consulted. The record's manifest declaring off throws `Error.estateEncryptionOff`. A
    /// manifest the catalog refuses does not stop an existing key from being returned; it
    /// throws `Error.manifestRefused` only when a first key would be minted for an absent
    /// or empty file.
    public static func provideKeyWithOrigin(for record: EstateRecord) throws -> (key: Data, origin: KeyOrigin) {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try provideKeyWithOrigin(for: record, custody: KeychainEstateKeyCustody())
        #else
        try refusePreEncryptionOrphan(record.databaseURL)
        if try recordKeyDeclaration(record) == .off {
            throw Error.estateEncryptionOff(databaseURL: record.databaseURL)
        }
        throw Error.unsupportedPlatform
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// `provideKeyWithOrigin(for:)` through the supplied custody.
    static func provideKeyWithOrigin(for record: EstateRecord, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> (key: Data, origin: KeyOrigin) {
        try provideDeclaredKeyWithOrigin(databaseURL: record.databaseURL,
                                         declaredBeforeCustody: { try recordKeyDeclaration(record) },
                                         declaredAtMint: { _ in try manifestEncryption(record) }, custody: custody)
    }
    #endif

    private static func recordKeyDeclaration(_ record: EstateRecord) throws -> EstateManifest.Encryption? {
        // A refused manifest is checked strictly at mint, not when returning an existing key.
        let declared = try? manifestEncryption(record)
        if record.kind == .transient, declared == .encrypted {
            throw Error.encryptedEstateKeyMissing(
                databaseURL: record.databaseURL,
                underlying: "transient estates cannot hold a Keychain key; only a registered estate may be encrypted")
        }
        return declared
    }

    /// The key for an estate file that is not a catalog record, with its origin.
    ///
    /// A non-nil `manifest` is the declaration, used as given, except that an `estate.json`
    /// declaring off in the file's own directory still throws `Error.estateEncryptionOff`;
    /// one the catalog refuses is not off there. Nil reads that `estate.json` through the
    /// catalog's gate: off throws `Error.estateEncryptionOff`, a refused manifest throws
    /// `Error.manifestRefused`, and an absent one declares nothing. Either read comes
    /// before any Keychain read.
    public static func provideKeyWithOrigin(databaseURL: URL, manifest: EstateManifest.Encryption?) throws
        -> (key: Data, origin: KeyOrigin)
    {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try provideKeyWithOrigin(databaseURL: databaseURL, manifest: manifest, custody: KeychainEstateKeyCustody())
        #else
        try refusePreEncryptionOrphan(databaseURL)
        if try urlKeyDeclaration(databaseURL: databaseURL, manifest: manifest) == .off {
            throw Error.estateEncryptionOff(databaseURL: databaseURL)
        }
        throw Error.unsupportedPlatform
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// `provideKeyWithOrigin(databaseURL:manifest:)` through the supplied custody.
    static func provideKeyWithOrigin(databaseURL: URL, manifest: EstateManifest.Encryption?, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws
        -> (key: Data, origin: KeyOrigin)
    {
        try provideDeclaredKeyWithOrigin(databaseURL: databaseURL,
                                         declaredBeforeCustody: { try urlKeyDeclaration(databaseURL: databaseURL, manifest: manifest) },
                                         declaredAtMint: { $0 }, custody: custody)
    }
    #endif

    /// The declaration a URL key call acts on. Explicit off needs no manifest read.
    /// With no declaration, read the directory's manifest through the catalog gate.
    /// Otherwise keep the given declaration unless the directory's manifest declares off.
    private static func urlKeyDeclaration(databaseURL: URL, manifest: EstateManifest.Encryption?) throws
        -> EstateManifest.Encryption?
    {
        guard let manifest else { return try directoryManifestEncryption(databaseURL) }
        return manifest != .off && directoryDeclaresOff(databaseURL) ? .off : manifest
    }
}
