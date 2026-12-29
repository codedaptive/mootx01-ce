// KeychainKeyStore+FixIts.swift
//
// The fix-it texts for a missing, malformed or unreadable estate key.

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

extension KeychainKeyStore {
    /// The fix-it for an estate key that is not in the Keychain (K-7, K-8).
    static func missingKeyFixIt(service: String, account: String) -> String {
        "the estate key (Keychain service \(service), account \(account)) is not in the Keychain. "
            + "MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. "
            + "Restore the Keychain item from your own backup (or a Keychain backup of this Mac), then start again."
    }

    static func encryptedEstateFixIt(service: String, account: String, estate: String, directory: URL) -> String {
        "the estate key (Keychain service \(service), account \(account)) is not in the Keychain, "
            + "and \(estate) in \(directory.path) is an encrypted estate. "
            + "MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. "
            + "Nothing was written. Restore the Keychain item from your own backup (or a Keychain backup of this Mac), then start again."
    }

    /// The fix-it for a stored item that is not a 32-byte key.
    static func malformedKeyFixIt(service: String, account: String) -> String {
        "the estate key (Keychain service \(service), account \(account)) in the Keychain is not a "
            + "\(keyByteCount)-byte key. MOOTx01 will not replace it: restore the item from your own backup, then start again."
    }

    /// The fix-it for any other Keychain status (locked, denied, unavailable).
    static func keychainFailureFixIt(status: OSStatus, service: String, account: String) -> String {
        "the Keychain refused access to the estate key (service \(service), account \(account), status \(status)). "
            + "Unlock the login Keychain or allow this app to access the item, then start again; "
            + "MOOTx01 makes no new key while the old one cannot be read."
    }
}
#endif
