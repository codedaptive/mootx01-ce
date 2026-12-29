import AriaMCPWire
import Foundation
import Security
import ServingLib

// The first-party lane's production root provider: a read-only lookup of the
// installation root in the macOS data-protection Keychain.

/// Reads the installation root from the macOS data-protection Keychain.
///
/// The query shape is the whole security argument, so it is spelled out rather
/// than assembled from configuration:
///
/// - `kSecUseDataProtectionKeychain: true` — REQUIRED. `kSecAttrAccessGroup` is
///   only enforced on macOS when the data-protection or synchronizable keychain
///   is selected. Without this flag the access group is advisory and the item
///   is not actually protected by it.
/// - `kSecAttrAccessGroup` — the FULLY EXPANDED runtime group read from the
///   signed entitlement, never a literal. An unexpanded group silently misses.
/// - `kSecAttrSynchronizable: false` — the root is device-bound. A
///   synchronizable item may have left this device.
/// - service and account are PROTOCOL CONSTANTS, never taken from a descriptor.
///   A descriptor is unauthenticated input until its MAC verifies under a key
///   found at this account; letting it name the account would let an attacker
///   point the reader at an item they control and verify their own forgery.
///
/// This provider only ever reads. It has no code path that adds, updates, or
/// deletes a Keychain item: creating the installation root belongs behind the
/// exclusive provider lock, because a root minted before an arbiter exists
/// is a credential with no owner.
public struct DataProtectionKeychainRootProvider: FirstPartyRootProviding {

    /// Performs the Keychain lookup. Injected so in-module tests can drive every
    /// failure path, including `errSecMissingEntitlement`, without entitlements.
    /// Internal because code outside AriaMCP must not choose the root.
    typealias ItemLookup = @Sendable (_ query: [String: Any]) -> (status: OSStatus, item: Any?)

    /// The fully expanded access group, e.g. `G94X5T5GK7.com.codedaptive.mootx01.shared`.
    private let accessGroup: String
    private let lookup: ItemLookup

    public let credentialGeneration: UInt64

    /// A provider that reads the root with `SecItemCopyMatching`.
    ///
    /// - Parameters:
    ///   - accessGroup: The fully expanded runtime entitlement value. Callers
    ///     read this from the signed bundle; it is never a compiled-in literal.
    ///   - credentialGeneration: The generation this provider serves.
    public init(accessGroup: String, credentialGeneration: UInt64 = 1) {
        self.init(accessGroup: accessGroup, credentialGeneration: credentialGeneration, lookup: { query in
            var result: CFTypeRef?
            let status = SecItemCopyMatching(query as CFDictionary, &result)
            return (status, result)
        })
    }

    /// A provider that reads the root through `lookup`.
    init(accessGroup: String, credentialGeneration: UInt64 = 1, lookup: @escaping ItemLookup) {
        self.accessGroup = accessGroup
        self.credentialGeneration = credentialGeneration
        self.lookup = lookup
    }

    /// The exact query this provider issues. Exposed so a test can assert the
    /// shape rather than trusting a comment about it.
    public var query: [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: ServingProfile.mootx01.keychainService,
            kSecAttrAccount as String: ServingProfile.mootx01.keychainAccount,
            kSecAttrAccessGroup as String: accessGroup,
            kSecUseDataProtectionKeychain as String: true,
            kSecAttrSynchronizable as String: false,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne,
        ]
    }

    public func installationRoot() async throws -> [UInt8] {
        // An empty or unexpanded group would make the query match nothing while
        // looking correct. Refuse before asking.
        guard !accessGroup.isEmpty, accessGroup.contains(".") else {
            throw FirstPartyAuthError.missingEntitlement
        }

        let (status, item) = lookup(query)
        switch status {
        case errSecSuccess:
            break
        case errSecMissingEntitlement:
            // NOT absence. See `FirstPartyAuthError.missingEntitlement`.
            throw FirstPartyAuthError.missingEntitlement
        case errSecItemNotFound:
            throw FirstPartyAuthError.rootUnavailable
        default:
            throw FirstPartyAuthError.keychainUnavailable
        }

        guard let data = item as? Data else { throw FirstPartyAuthError.rootMalformed }
        guard data.count == FirstPartyAuthProtocol.rootKeyByteCount else {
            throw FirstPartyAuthError.rootMalformed
        }
        return Array(data)
    }
}
