// EstateOpenPosture+provideDeclaredKeyWithOrigin.swift
//
// The key for an estate, with its origin, under a declaration its caller supplies.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

#if canImport(Security) && canImport(PersistenceKitSQLite)
import Foundation
import PersistenceKit
import PersistenceKitSQLite

extension EstateOpenPosture {

    static func provideDeclaredKeyWithOrigin(databaseURL: URL,
                                             declaredBeforeCustody: () throws -> EstateManifest.Encryption?,
                                             declaredAtMint: (EstateManifest.Encryption?) throws -> EstateManifest.Encryption?,
                                             custody: any GLKEstateKeyCustody) throws
        -> (key: Data, origin: KeyOrigin)
    {
        try refusePreEncryptionOrphan(databaseURL)
        try refuseNewEstateInsideInstallTree(databaseURL)
        let declared = try declaredBeforeCustody()
        if declared == .off { throw Error.estateEncryptionOff(databaseURL: databaseURL) }
        let state = fileState(at: databaseURL)
        if state == .ciphertext {
            do {
                let key = try custodyExistingKey(databaseURL: databaseURL, custody: custody)
                return (key, .existing)
            } catch {
                throw Error.encryptedEstateKeyMissing(databaseURL: databaseURL, underlying: custodyDetail(error))
            }
        }
        if declared == .plaintext { throw Error.plaintextDeclared(databaseURL: databaseURL) }
        let account = KeychainKeyStore.estateAccount(for: databaseURL)
        for accessGroup in lookupAccessGroups {
            if let existing = try custody.probeExistingKey(account: account, accessGroup: accessGroup) {
                return (existing, .existing)
            }
        }
        if let existing = try anyGroupKey(databaseURL: databaseURL, custody: custody) { return (existing, .existing) }
        if state == .absent || state == .empty, try declaredAtMint(declared) == .encrypted {
            throw Error.encryptedManifestWithoutKey(
                database: databaseURL,
                manifest: databaseURL.deletingLastPathComponent().appendingPathComponent(EstateCatalogNames.manifest))
        }
        do {
            let key: Data
            let origin: KeyOrigin
            do {
                key = try custody.createFirstKey(account: account, accessGroup: mintAccessGroup)
                origin = .minted
            } catch StorageError.duplicateKey(_, _) {
                key = try custody.loadKey(account: account, accessGroup: mintAccessGroup)
                origin = .existing
            }
            guard key.count == keyByteCount else { throw Error.malformedKey(count: key.count) }
            return (key, origin)
        } catch let error as Error {
            throw error
        } catch {
            throw Error.keychainUnavailable(custodyDetail(error))
        }
    }
}
#endif
