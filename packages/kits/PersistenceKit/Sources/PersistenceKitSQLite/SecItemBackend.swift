// SecItemBackend.swift
//
// The SecItemBackend struct: the KeychainItemBackend that calls Security's SecItem functions.

import Foundation
import CryptoKit
import PersistenceKit
import EstateEncryption

#if canImport(Security)
import Security

/// Implements item operations with Security's SecItem calls.
struct SecItemBackend: KeychainItemBackend {
    func copyItem(service: String, account: String, accessGroup: String?) -> (status: OSStatus, data: Data?) {
        var q = baseQuery(service: service, account: account, accessGroup: accessGroup)
        q[kSecReturnData as String] = true
        q[kSecMatchLimit as String] = kSecMatchLimitOne
        var out: CFTypeRef?
        let status = SecItemCopyMatching(q as CFDictionary, &out)
        return (status, out as? Data)
    }

    func addItem(service: String, account: String, accessGroup: String?, data: Data) -> OSStatus {
        var q = baseQuery(service: service, account: account, accessGroup: accessGroup)
        q[kSecValueData as String] = data
        q[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        return SecItemAdd(q as CFDictionary, nil)
    }

    func deleteItem(service: String, account: String, accessGroup: String?) -> OSStatus {
        SecItemDelete(baseQuery(service: service, account: account, accessGroup: accessGroup) as CFDictionary)
    }

    private func baseQuery(service: String, account: String, accessGroup: String?) -> [String: Any] {
        var q: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        if let accessGroup {
            q[kSecAttrAccessGroup as String] = accessGroup
        }
        return q
    }
}
#endif
