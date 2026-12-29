import Foundation
#if canImport(Security)
import Security
#endif

#if canImport(Security)
/// The production Keychain seam: the exact query shape against the
/// data-protection Keychain.
///
/// Service and account are PROTOCOL CONSTANTS from `FirstPartyAuthProtocol`
/// (never caller input); the access group is the runtime-expanded value from
/// the shell's own signed entitlements. Adds pin
/// `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` and non-synchronizable
/// — the root is device-bound.
///
/// Conforms to `ProductionCredentialAuthority`: pairing this type
/// with a proof-layout lock or a non-nil proof context fails closed before
/// any `SecItem*` call is reachable.
public struct DataProtectionKeychainAuthority: KeychainItemAuthority, ProductionCredentialAuthority {

    public init() {}

    /// `SecItemCopyMatching` with the exact contract query:
    /// `kSecUseDataProtectionKeychain: true` (without it the access group is
    /// advisory on macOS), non-synchronizable (device-bound root), and the
    /// caller's runtime-expanded group.
    public func copyItem(
        service: String, account: String, accessGroup: String
    ) -> KeychainReadResult {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecAttrAccessGroup as String: accessGroup,
            kSecUseDataProtectionKeychain as String: true,
            kSecAttrSynchronizable as String: false,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne,
        ]
        var item: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &item)
        switch status {
        case errSecSuccess:
            guard let data = item as? Data else { return .unavailable }
            return .found(Array(data))
        case errSecItemNotFound:
            return .notFound
        case errSecMissingEntitlement:
            return .missingEntitlement
        case errSecInteractionNotAllowed:
            return .interactionRequired
        default:
            return .unavailable
        }
    }

    /// `SecItemAdd` with the exact contract attributes, pinning
    /// `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`.
    public func addItem(
        service: String, account: String, accessGroup: String, data: [UInt8]
    ) -> KeychainWriteStatus {
        let attributes: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecAttrAccessGroup as String: accessGroup,
            kSecUseDataProtectionKeychain as String: true,
            kSecAttrSynchronizable as String: false,
            kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
            kSecValueData as String: Data(data),
        ]
        let status = SecItemAdd(attributes as CFDictionary, nil)
        switch status {
        case errSecSuccess:
            return .added
        case errSecDuplicateItem:
            return .duplicate
        case errSecMissingEntitlement:
            return .missingEntitlement
        default:
            return .unavailable
        }
    }
}
#endif
