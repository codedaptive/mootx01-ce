// EstateOpenPosture+CustodyHelpers.swift
//
// The any-group key read and the custody failure text the key calls share.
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

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// Read through custody with no access group named, so every accessible
    /// group is searched. nil when no item exists; throws when custody fails
    /// or the item is malformed. Never creates.
    static func anyGroupKey(databaseURL: URL, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> Data? {
        do {
            guard let key = try custody.loadExistingKey(
                account: KeychainKeyStore.estateAccount(for: databaseURL), accessGroup: nil) else { return nil }
            guard key.count == keyByteCount else { throw Error.malformedKey(count: key.count) }
            return key
        } catch let error as Error {
            throw error
        } catch {
            throw Error.keychainUnavailable(custodyDetail(error))
        }
    }
    #endif

    /// The text a custody failure carries into a posture error: the Keychain
    /// store's fix-it reason as given, or the posture error's own detail.
    static func custodyDetail(_ error: Swift.Error) -> String {
        switch error {
        case let StorageError.backendUnavailable(reason): return reason
        case let Error.keychainUnavailable(detail): return detail
        default: return "\(error)"
        }
    }
}
