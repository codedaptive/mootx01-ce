// EstateOpenPosture+KeychainProbes.swift
//
// The read-only Keychain probes: key-item presence and existing-key read.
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
    /// The Keychain query the encryption-pending probe makes: attributes only,
    /// never `kSecReturnData`, so no key bytes are read, and with an
    /// `LAContext` whose `interactionNotAllowed` is set, so an item that would
    /// need user interaction fails with `errSecInteractionNotAllowed` instead
    /// of prompting. The context is the current form of
    /// `kSecUseAuthenticationUIFail`, which the SDK deprecates in its favour.
    ///
    /// Why both: SecItem.h says the authentication setting applies only to
    /// Data Protection keychain items and a legacy (file-based) item "will
    /// still activate UI if needed"; what needs it there is decrypting the
    /// secret, which an attributes-only read does not ask for. Same service,
    /// account and group shape as `probeExistingKey`.
    /// Separate from the probe so a test can assert what the query asks for.
    static func keyItemExistsQuery(account: String, accessGroup: String?) -> [String: Any] {
        var query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: MootProductIdentity.Keychain.estateKeyService,
            kSecAttrAccount as String: account,
            kSecReturnAttributes as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne,
        ]
        #if canImport(LocalAuthentication)
        let context = LAContext()
        context.interactionNotAllowed = true
        query[kSecUseAuthenticationContext as String] = context
        #endif
        if let accessGroup { query[kSecAttrAccessGroup as String] = accessGroup }
        return query
    }

    /// Whether a key item exists for `account` in `accessGroup` (nil: every
    /// group this process may reach), through `keyItemExistsQuery`. It never
    /// reads key bytes, never prompts and never creates, so it cannot check
    /// the key's length: a malformed item still answers true, and the open or
    /// `mootx01 upgrade` that loads it reports the malformation. Throws when
    /// the Keychain fails, including `errSecInteractionNotAllowed` (a locked
    /// Keychain), which is never mistaken for "no key".
    static func keyItemExists(account: String, accessGroup: String?) throws -> Bool {
        let query = keyItemExistsQuery(account: account, accessGroup: accessGroup)
        var out: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &out)
        switch status {
        case errSecSuccess:
            return true
        case errSecItemNotFound:
            return false
        case errSecMissingEntitlement:
            // An unsigned or wrongly entitled build cannot see the shared
            // access group: absent for THIS group, as in `probeExistingKey`;
            // the no-group probe that follows still searches what it can reach.
            return false
        case let other:
            throw Error.keychainUnavailable(
                "SecItemCopyMatching (attributes only) failed (\(other)) for access group \(accessGroup ?? "default")")
        }
    }

    /// Read an existing key without creating one. nil when the item is absent;
    /// throws when the Keychain itself fails, so a locked or broken Keychain is
    /// never mistaken for "no key yet" (which would mint a second key over a
    /// real one). Uses the same query shape KeychainKeyStore uses; the account
    /// comes from KeychainKeyStore.estateAccount so the derivation is never
    /// duplicated.
    static func probeExistingKey(account: String, accessGroup: String?) throws -> Data? {
        var query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: MootProductIdentity.Keychain.estateKeyService,
            kSecAttrAccount as String: account,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne,
        ]
        if let accessGroup { query[kSecAttrAccessGroup as String] = accessGroup }
        var out: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &out)
        switch status {
        case errSecSuccess:
            guard let data = out as? Data else { throw Error.malformedKey(count: 0) }
            guard data.count == keyByteCount else { throw Error.malformedKey(count: data.count) }
            return data
        case errSecItemNotFound:
            return nil
        case errSecMissingEntitlement:
            // An unsigned or wrongly entitled build cannot see the shared access
            // group. Absent for THIS group, so the default-group probe and the
            // first-key path can still run; a genuinely unavailable Keychain
            // surfaces from createFirstKey or loadKey instead.
            return nil
        case let other:
            throw Error.keychainUnavailable(
                "SecItemCopyMatching failed (\(other)) for access group \(accessGroup ?? "default")")
        }
    }
    #endif
}
