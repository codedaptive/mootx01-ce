// EstateOpenPosture+relocateKey.swift
//
// Moving an estate's key to the account of a new path.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

import EstateEncryption
import Foundation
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

    /// Move an estate's key to the account of a new path. The account is a
    /// hash of the estate file's path, so a capsule that moves the file must
    /// move the key first or the moved estate fails closed on its next open.
    ///
    /// Both accounts are read before anything is written, the new one in every
    /// lookup group.
    /// With no key at the new path, the key found at the old path (shared group
    /// first, then default) is stored under the new account in the group new
    /// keys are minted into, and only then deleted from the old account; the
    /// call returns true. With no key at either path it returns false (a
    /// plaintext estate, or one never keyed).
    ///
    /// A key held at the new path is never overwritten or removed:
    /// - It cannot be read: throws `Error.keyConflict`, whatever the old path holds.
    /// - The old path has a key: throws `Error.keyConflict` when any key held at
    ///   the new path differs from it; when all are equal, returns false and
    ///   every item stays.
    /// - The old path has no key: throws `Error.keyConflict` when a file exists
    ///   at the new path, because the key belongs to that database; otherwise
    ///   returns false, which is how a run interrupted after the key moved resumes.
    ///
    /// A failed read of the old account throws the custody's error.
    @discardableResult
    public static func relocateKey(from oldDatabaseURL: URL, to newDatabaseURL: URL) throws -> Bool {
        #if canImport(Security) && canImport(PersistenceKitSQLite)
        return try relocateKey(from: oldDatabaseURL, to: newDatabaseURL, custody: KeychainEstateKeyCustody())
        #else
        throw Error.unsupportedPlatform
        #endif
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    /// Relocate a key through one custody for every probe, store and disposal.
    @discardableResult
    static func relocateKey(from oldDatabaseURL: URL, to newDatabaseURL: URL, custody: any GLKEstateKeyCustody = KeychainEstateKeyCustody()) throws -> Bool {
        let oldAccount = KeychainKeyStore.estateAccount(for: oldDatabaseURL)
        var found: Data?
        for accessGroup in lookupAccessGroups {
            if let key = try custody.probeExistingKey(account: oldAccount, accessGroup: accessGroup) { found = key; break }
        }
        let newAccount = KeychainKeyStore.estateAccount(for: newDatabaseURL)
        let held = destinationKeys(account: newAccount, custody: custody)
        if !held.isEmpty {
            let isConflict = held.contains(nil)
                || (found.map { key in held.contains { $0 != key } }
                    ?? FileManager.default.fileExists(atPath: newDatabaseURL.path))
            if isConflict { throw Error.keyConflict(destination: newDatabaseURL) }
            return false
        }
        guard let key = found else { return false }
        do {
            try custody.storeKey(key, account: newAccount, accessGroup: mintAccessGroup)
        } catch {
            throw Error.keychainUnavailable("relocating the estate key: \(error)")
        }
        // The copy is in place; the old item is now surplus. A failure here
        // leaves two items holding one key, which the next relocation call sees
        // as equal keys and leaves in place: harmless.
        for failure in disposeKey(databaseURL: oldDatabaseURL, custody: custody) {
            GLKLog.kit.error("estate key relocated but the old item could not be removed: \(String(describing: failure), privacy: .public)")
        }
        return true
    }

    /// The keys held for `account` across the lookup groups; nil stands for one that could not be read.
    private static func destinationKeys(account: String, custody: any GLKEstateKeyCustody) -> [Data?] {
        var keys: [Data?] = []
        for accessGroup in lookupAccessGroups {
            do {
                if let key = try custody.probeExistingKey(account: account, accessGroup: accessGroup) { keys.append(key) }
            } catch {
                keys.append(nil)
            }
        }
        return keys
    }
    #endif
}
