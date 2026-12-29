// EstateOpenPosture+disposeKey.swift
//
// Disposing an estate's key from every access group.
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

    /// Dispose the estate's key from both access groups so it never outlives
    /// the data it protected. A missing item is not an error. Keychain failures
    /// are returned rather than thrown, for the caller to act on: `db delete`
    /// fails on them and keeps the catalog record so a rerun finishes the
    /// disposal.
    @discardableResult
    public static func disposeKey(databaseURL: URL) -> [Swift.Error] {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return disposeKey(databaseURL: databaseURL, custody: KeychainEstateKeyCustody())
        #else
        return []
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// Dispose an estate's key through the supplied custody, returning failures.
    @discardableResult
    static func disposeKey(databaseURL: URL, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) -> [Swift.Error] {
        var failures: [Swift.Error] = []
        for accessGroup in lookupAccessGroups {
            do {
                try custody.deleteKey(account: KeychainKeyStore.estateAccount(for: databaseURL), accessGroup: accessGroup)
            } catch {
                failures.append(error)
            }
        }
        return failures
    }
    #endif
}
