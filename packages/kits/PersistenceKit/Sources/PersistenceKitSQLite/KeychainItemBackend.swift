// KeychainItemBackend.swift
//
// The Keychain item operations KeychainKeyStore needs, as a package seam.

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

/// The Keychain item operations KeychainKeyStore needs, in SecItem terms.
/// Package access lets test support supply in-memory items without changing key logic.
package protocol KeychainItemBackend: Sendable {
    /// Returns the matching item's status and data, if available.
    func copyItem(service: String, account: String, accessGroup: String?) -> (status: OSStatus, data: Data?)
    /// Adds an item and returns its status, including duplicate-item failures.
    func addItem(service: String, account: String, accessGroup: String?, data: Data) -> OSStatus
    /// Deletes matching items and returns the operation's status.
    func deleteItem(service: String, account: String, accessGroup: String?) -> OSStatus
}
#endif
