// macOS-only: the live connector reads this process's signed entitlements and the
// data-protection Keychain. iOS is embedded-only, and its factories return
// UnavailableCommunityDaemonConnector.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation
import MootProductIdentity
import Security

extension CommunityDaemonConnections {
    static func liveConnector(
        requiredFirstPartyProvider: FirstPartyProviderClientContract?,
        verifiesCommunityContract: Bool,
        restrictsRecallToExportable: Bool
    ) -> any CommunityDaemonConnecting {
        guard let environment = CommunityDaemonEnvironment.resolve() else {
            return UnavailableCommunityDaemonConnector()
        }

        let rootProvider = CommunityInstallationRootProvider(
            accessGroup: environment.keychainAccessGroup
        )
        let authenticator = FirstPartyDaemonAuthenticator(rootProvider: rootProvider)
        let descriptorURL = environment.descriptorURL
        let readiness = DaemonReadiness(
            requiredFirstPartyProvider: requiredFirstPartyProvider,
            restrictsRecallToExportable: restrictsRecallToExportable,
            loadDescriptor: {
                try CommunityDaemonDescriptorFile.load(from: descriptorURL)
            },
            authenticate: { descriptor, vector in
                try await authenticator.authenticate(descriptor, vector: vector)
            }
        )
        return CommunityDaemonConnector(
            readiness: readiness,
            verifiesCommunityContract: verifiesCommunityContract
        )
    }
}

private struct CommunityDaemonEnvironment: Sendable {
    let descriptorURL: URL
    let keychainAccessGroup: String

    static func resolve() -> Self? {
        guard let appGroup = signedEntitlementValues(
            key: "com.apple.security.application-groups"
        ).first(where: { $0.hasSuffix(MootProductIdentity.Apple.appGroup) }),
        let keychainGroup = signedEntitlementValues(
            key: "keychain-access-groups"
        ).first(where: { $0.hasSuffix(MootProductIdentity.Keychain.sharedAccessGroup) }),
        let container = FileManager.default.containerURL(
            forSecurityApplicationGroupIdentifier: appGroup
        ) else {
            return nil
        }

        let descriptorURL = container
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("Application Support", isDirectory: true)
            .appendingPathComponent("MOOTx01", isDirectory: true)
            .appendingPathComponent("daemon-descriptor.v2.json", isDirectory: false)
        return Self(descriptorURL: descriptorURL, keychainAccessGroup: keychainGroup)
    }

    private static func signedEntitlementValues(key: String) -> [String] {
        guard let task = SecTaskCreateFromSelf(nil),
              let raw = SecTaskCopyValueForEntitlement(task, key as CFString, nil),
              let values = raw as? [String] else {
            return []
        }
        return values
    }
}

private struct CommunityInstallationRootProvider: FirstPartyInstallationRootProviding {
    private let accessGroup: String

    init(accessGroup: String) {
        self.accessGroup = accessGroup
    }

    func installationRoot() async throws -> [UInt8] {
        guard !accessGroup.isEmpty, accessGroup.contains(".") else {
            throw CommunityInstallationRootError.missingEntitlement
        }
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: ServingProfile.mootx01.keychainService,
            kSecAttrAccount as String: ServingProfile.mootx01.keychainAccount,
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
            break
        case errSecMissingEntitlement:
            throw CommunityInstallationRootError.missingEntitlement
        case errSecItemNotFound:
            throw CommunityInstallationRootError.unavailable
        default:
            throw CommunityInstallationRootError.keychainFailure
        }
        guard let data = item as? Data,
              data.count == FirstPartyAuthProtocol.rootKeyByteCount else {
            throw CommunityInstallationRootError.malformed
        }
        return Array(data)
    }
}

private enum CommunityInstallationRootError: Error {
    case missingEntitlement
    case unavailable
    case keychainFailure
    case malformed
}

#endif // os(macOS)
