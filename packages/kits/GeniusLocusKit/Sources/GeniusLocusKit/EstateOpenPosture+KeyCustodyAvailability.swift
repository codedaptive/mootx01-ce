// EstateOpenPosture+KeyCustodyAvailability.swift
//
// Whether this platform can hold an estate key, and the access groups keys use.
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

    /// True when this platform can hold an estate key at all. Tests that need
    /// the Keychain skip rather than fail where it is unavailable.
    public static var isKeyCustodyAvailable: Bool {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return true
        #else
        return false
        #endif
    }

    /// The access group a NEW key is minted into: the shared group on macOS so
    /// the app and a spawned server read one item; the default group on iOS,
    /// which has no spawned peer and no shared-group entitlement.
    static var mintAccessGroup: String? {
        #if os(iOS)
        return nil
        #else
        return MootProductIdentity.Keychain.sharedAccessGroup
        #endif
    }

    /// Lookup order: the shared group first, so a migrated estate keeps using
    /// its shared item, then the default group for estates keyed before the
    /// shared group existed.
    static var lookupAccessGroups: [String?] { [MootProductIdentity.Keychain.sharedAccessGroup, nil] }
}
