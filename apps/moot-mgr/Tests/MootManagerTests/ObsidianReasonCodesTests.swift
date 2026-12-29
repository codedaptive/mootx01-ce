import Testing
@testable import MootManager

@Suite struct ObsidianReasonCodesTests {
    @Test(arguments: [("vault-authorization-missing", "vault-authorization-missing"), ("vault-access-revoked", "vault-access-revoked"), ("sync-not-retryable", "sync-not-retryable"), ("unexpected-failure", "unexpected-failure"), ("daemon-blocked", "daemon-blocked"), ("private text", "unknown"), ("encode-failed", "unknown")])
    func filtersReasons(_ input: String, _ expected: String) {
        #expect(ObsidianReasonCodes.filter(input) == expected)
    }
}
