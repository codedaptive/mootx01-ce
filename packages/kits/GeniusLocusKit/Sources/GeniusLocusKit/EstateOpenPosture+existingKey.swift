// EstateOpenPosture+existingKey.swift
//
// The key of an estate that already exists as ciphertext.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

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

    /// The key of an existing estate file; never creates one.
    ///
    /// Reads the `estate.json` in the file's own directory through the catalog's gate
    /// before any Keychain read: off throws `Error.estateEncryptionOff`, and a manifest
    /// the catalog refuses throws `Error.manifestRefused`. The gate judges the manifest
    /// under the directory's name, so a catalog record renamed without moving its
    /// directory is refused here.
    public static func existingKey(databaseURL: URL) throws -> Data {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try existingKey(databaseURL: databaseURL, custody: KeychainEstateKeyCustody())
        #else
        if try directoryManifestEncryption(databaseURL) == .off { throw Error.estateEncryptionOff(databaseURL: databaseURL) }
        throw Error.unsupportedPlatform
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// `existingKey(databaseURL:)` through the supplied custody.
    static func existingKey(databaseURL: URL, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> Data {
        if try directoryManifestEncryption(databaseURL) == .off { throw Error.estateEncryptionOff(databaseURL: databaseURL) }
        return try custodyExistingKey(databaseURL: databaseURL, custody: custody)
    }
    #endif
}
