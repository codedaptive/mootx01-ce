// EstateOpenPosture+provideKey.swift
//
// The key for an estate, without its origin.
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

    /// `provideKeyWithOrigin(for:)` without the origin. Removed in R-81 step 3
    /// once callers switch to `provideKeyWithOrigin(for:)`.
    public static func provideKey(for record: EstateRecord) throws -> Data {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try provideKey(for: record, custody: KeychainEstateKeyCustody())
        #else
        return try provideKeyWithOrigin(for: record).key
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// Provide a catalog record's key through the supplied custody.
    static func provideKey(for record: EstateRecord, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> Data {
        try provideKeyWithOrigin(for: record, custody: custody).key
    }
    #endif

    /// `provideKeyWithOrigin(databaseURL:manifest:)` without the origin. Removed in R-81
    /// step 3 once callers switch to `provideKeyWithOrigin(databaseURL:manifest:)`.
    public static func provideKey(databaseURL: URL, manifest: EstateManifest.Encryption?) throws -> Data {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try provideKey(databaseURL: databaseURL, manifest: manifest, custody: KeychainEstateKeyCustody())
        #else
        return try provideKeyWithOrigin(databaseURL: databaseURL, manifest: manifest).key
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// Provide a database file's key through the supplied custody.
    static func provideKey(databaseURL: URL, manifest: EstateManifest.Encryption?, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> Data {
        try provideKeyWithOrigin(databaseURL: databaseURL, manifest: manifest, custody: custody).key
    }
    #endif
}
