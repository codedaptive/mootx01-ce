// EstateOpenPosture+encryptionPending.swift
//
// Whether a plaintext estate holds a key: encryption pending.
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

    /// The notice an open reports for an estate whose file is still plaintext
    /// while a key exists for it (R-32): `mootx01 upgrade` encrypts it with
    /// that key. GeniusLocusKit owns the wording; callers print it as given.
    public static let encryptionPendingNotice = "encryption pending: run mootx01 upgrade"

    public static func encryptionPending(for record: EstateRecord) throws -> Bool {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try encryptionPending(for: record, custody: KeychainEstateKeyCustody())
        #else
        guard case .sqlite = record.backend else { return false }
        if let declared = try manifestEncryption(record), declared != .encrypted { return false }
        guard fileState(at: record.databaseURL) == .plaintext else { return false }
        return pendingKeyHeld(databaseURL: record.databaseURL, registered: record.kind == .registered)
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    static func encryptionPending(for record: EstateRecord, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> Bool {
        guard case .sqlite = record.backend else { return false }
        if let declared = try manifestEncryption(record), declared != .encrypted { return false }
        guard fileState(at: record.databaseURL) == .plaintext else { return false }
        return try pendingKeyHeld(databaseURL: record.databaseURL, registered: record.kind == .registered, custody: custody)
    }
    #endif

    public static func encryptionPending(databaseURL: URL, registered: Bool) throws -> Bool {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try encryptionPending(databaseURL: databaseURL, registered: registered, custody: KeychainEstateKeyCustody())
        #else
        if let declared = try directoryManifestEncryption(databaseURL), declared != .encrypted { return false }
        guard fileState(at: databaseURL) == .plaintext else { return false }
        return pendingKeyHeld(databaseURL: databaseURL, registered: registered)
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    static func encryptionPending(databaseURL: URL, registered: Bool, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> Bool {
        if let declared = try directoryManifestEncryption(databaseURL), declared != .encrypted { return false }
        guard fileState(at: databaseURL) == .plaintext else { return false }
        return try pendingKeyHeld(databaseURL: databaseURL, registered: registered, custody: custody)
    }

    static func pendingKeyHeld(databaseURL: URL, registered: Bool, custody: any GLKEstateKeyCustody) throws -> Bool {
        #if MOOTX01_HARNESS_KEYFILE
        return registered && harnessKeyPathOccupied(databaseURL)
        #else
        guard registered else { return false }
        let account = KeychainKeyStore.estateAccount(for: databaseURL)
        for accessGroup in lookupAccessGroups {
            if try custody.keyItemExists(account: account, accessGroup: accessGroup) { return true }
        }
        return false
        #endif
    }
    #else
    static func pendingKeyHeld(databaseURL: URL, registered: Bool) -> Bool {
        #if MOOTX01_HARNESS_KEYFILE
        return registered && harnessKeyPathOccupied(databaseURL)
        #else
        return false
        #endif
    }
    #endif
}
