import Foundation
import LocusKit

// EstateKeyDisposal.swift — Explicit disposal of an estate's identity key.
//
// This surface deletes only the estate's private signing key through an
// EstateIdentityKeyStore. It never loads or mints a key and does not dispose
// of the database key. A missing item succeeds; store failures are logged
// and rethrown unchanged.
//
// The intended caller is the elevated mootx01 `db delete` (R-217 items 4–5).
// After its checks, that command reads the estate UUID through the kits and
// disposes of the identity key before removing anything. It separately
// disposes of the database key through EstateOpenPosture.disposeKey after
// removing the estate's files (R-216, R-33). An identity-key deletion failure
// must leave the files and catalog record intact so the delete can be retried.
//
// GeniusLocusKit.destroy tears down only derived recall state and vectors,
// then closes the estate. It disposes of no key and rewrites no canonical row.

public extension GeniusLocusKit {

    /// Delete the estate's private identity key from the supplied store.
    ///
    /// Intended for the elevated `mootx01 db delete` before it removes any
    /// estate files (R-217). This calls the store's delete exactly once without
    /// loading or minting a key. A missing item is success under the store's
    /// contract. The database key is not touched; `db delete` disposes of it
    /// separately through `EstateOpenPosture.disposeKey(databaseURL:)`.
    ///
    /// - Parameters:
    ///   - estateID: The estate UUID identifying the private signing key.
    ///   - store: The identity-key store, defaulting to the production Keychain store.
    /// - Throws: Any store deletion error, logged and rethrown unchanged.
    static func disposeEstateIdentityKey(
        forEstateID estateID: UUID,
        store: any EstateIdentityKeyStore = KeychainEstateIdentityKeyStore()
    ) throws {
        do {
            try store.deletePrivateKey(forEstateID: estateID)
            GLKLog.keyDisposal.info(
                "disposeEstateIdentityKey: identity key deleted for \(estateID, privacy: .public)"
            )
        } catch {
            GLKLog.keyDisposal.error(
                "disposeEstateIdentityKey: identity key deletion failed for \(estateID, privacy: .public): \(error, privacy: .public)"
            )
            throw error
        }
    }
}
