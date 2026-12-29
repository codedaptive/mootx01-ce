// EstateOpenPosture+custodyExistingKey.swift
//
// The custody read of an existing estate's key, for a declaration already settled.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

#if canImport(Security) && canImport(PersistenceKitSQLite)
import Foundation
import PersistenceKit
import PersistenceKitSQLite

extension EstateOpenPosture {

    /// The existing key for a path whose declaration is already settled: the record
    /// forms, and a URL form after its declaration. Never creates a key.
    ///
    /// It reads no manifest. A renamed record's name differs from its directory's, so
    /// reading the directory's manifest here would judge the record's own manifest under
    /// the directory's name and refuse it.
    static func custodyExistingKey(databaseURL: URL, custody: any GLKEstateKeyCustody) throws -> Data {
        let account = KeychainKeyStore.estateAccount(for: databaseURL)
        for accessGroup in lookupAccessGroups {
            if let existing = try custody.probeExistingKey(account: account, accessGroup: accessGroup) {
                return existing
            }
        }
        do {
            let key = try custody.loadKey(account: account, accessGroup: nil)
            guard key.count == keyByteCount else { throw Error.malformedKey(count: key.count) }
            return key
        } catch let error as Error {
            throw error
        } catch {
            throw Error.keychainUnavailable(custodyDetail(error))
        }
    }
}
#endif
