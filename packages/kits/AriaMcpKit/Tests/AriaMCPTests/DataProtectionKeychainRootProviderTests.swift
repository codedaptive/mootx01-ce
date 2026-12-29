import Testing
import Foundation
import Security
import ServingLib
@testable import AriaMCP

// Tests for `DataProtectionKeychainRootProvider`: the Keychain query shape and
// how the lookup outcomes it covers (`errSecMissingEntitlement`, a short root)
// and the refused unexpanded group map to `FirstPartyAuthError`.

@Suite struct DataProtectionKeychainRootProviderTests {

    @Test("errSecMissingEntitlement is reported as missing entitlement, not as a missing item")
    func missingEntitlementIsNotAbsence() async throws {
        let provider = DataProtectionKeychainRootProvider(
            accessGroup: "G94X5T5GK7.com.codedaptive.mootx01.shared",
            lookup: { _ in (errSecMissingEntitlement, nil) }
        )
        await #expect(throws: FirstPartyAuthError.missingEntitlement) {
            try await provider.installationRoot()
        }
    }

    @Test("The Keychain query selects the data-protection keychain and a non-synchronizable item")
    func keychainQueryShape() {
        let provider = DataProtectionKeychainRootProvider(
            accessGroup: "G94X5T5GK7.com.codedaptive.mootx01.shared", lookup: { _ in (errSecSuccess, nil) }
        )
        let query = provider.query
        // Without the data-protection flag, kSecAttrAccessGroup is not enforced
        // on macOS — the group would be advisory and the item unprotected.
        #expect(query[kSecUseDataProtectionKeychain as String] as? Bool == true)
        #expect(query[kSecAttrSynchronizable as String] as? Bool == false)
        #expect(query[kSecAttrService as String] as? String == ServingProfile.mootx01.keychainService)
        #expect(query[kSecAttrAccount as String] as? String == ServingProfile.mootx01.keychainAccount)
        #expect(query[kSecAttrAccessGroup as String] as? String == "G94X5T5GK7.com.codedaptive.mootx01.shared")
    }

    @Test("An unexpanded or empty access group is refused before the Keychain is asked")
    func unexpandedAccessGroupRefused() async throws {
        for group in ["", "shared"] {
            let provider = DataProtectionKeychainRootProvider(
                accessGroup: group,
                lookup: { _ in Issue.record("Keychain must not be queried"); return (errSecSuccess, nil) }
            )
            await #expect(throws: FirstPartyAuthError.missingEntitlement) {
                try await provider.installationRoot()
            }
        }
    }

    @Test("A root of the wrong length is malformed, never padded")
    func shortRootIsMalformed() async throws {
        let provider = DataProtectionKeychainRootProvider(
            accessGroup: "G94X5T5GK7.com.codedaptive.mootx01.shared",
            lookup: { _ in (errSecSuccess, Data(repeating: 0x01, count: 16)) }
        )
        await #expect(throws: FirstPartyAuthError.rootMalformed) {
            try await provider.installationRoot()
        }
    }
}
